import * as assert from 'assert';
import { createHash } from 'crypto';
import * as fs from 'fs';
import * as path from 'path';
import * as vscode from 'vscode';

function pinnedLspBinary(): { path: string; sha256: string } {
    const server = process.env.TELOS_TEST_LSP_PATH;
    const expectedSha256 = process.env.TELOS_TEST_LSP_SHA256?.toLowerCase();
    assert.ok(
        server && path.isAbsolute(server),
        'test runner must provide an absolute TELOS_TEST_LSP_PATH'
    );
    assert.ok(
        expectedSha256 && /^[0-9a-f]{64}$/.test(expectedSha256),
        'test runner must provide TELOS_TEST_LSP_SHA256'
    );

    const resolvedPath = path.resolve(server);
    const stat = fs.statSync(resolvedPath, { throwIfNoEntry: false });
    assert.ok(stat?.isFile(), `telos-lsp is not a file: ${resolvedPath}`);
    const actualSha256 = createHash('sha256')
        .update(fs.readFileSync(resolvedPath))
        .digest('hex');
    assert.strictEqual(actualSha256, expectedSha256, `telos-lsp SHA-256 changed: ${resolvedPath}`);
    return { path: resolvedPath, sha256: actualSha256 };
}

function recordLspBinary(stage: string, expected: { path: string; sha256: string }): void {
    const current = pinnedLspBinary();
    assert.deepStrictEqual(current, expected, `telos-lsp identity changed ${stage}`);
    console.log(`[telos-e2e] ${stage}: ${current.path} sha256=${current.sha256}`);
}

interface AnalysisPublicationStatus {
    phase?: string;
    complete?: boolean;
    generation?: number;
    analyzedFiles?: number;
    message?: string;
}

interface InlayHintTraceEvent {
    kind: string;
    monoNs: string;
    uri?: string;
    version?: number;
    hints?: { label: string; line: number; character: number }[];
    error?: string;
}

async function inlayHintTrace(): Promise<InlayHintTraceEvent[]> {
    return (await vscode.commands.executeCommand<InlayHintTraceEvent[]>(
        'telos.inspectTestInlayHintTrace'
    )) ?? [];
}

async function waitForInlayHint(
    document: vscode.TextDocument,
    expectedLabel: string,
    timeoutMs = 30_000
): Promise<InlayHintTraceEvent> {
    const deadline = Date.now() + timeoutMs;
    let lastEvents: InlayHintTraceEvent[] = [];
    while (Date.now() < deadline) {
        lastEvents = await inlayHintTrace();
        const failed = lastEvents.find(event =>
            event.kind === 'inlay-provider-error' && event.uri === document.uri.toString()
        );
        assert.ok(!failed, `inlay hint provider failed: ${JSON.stringify(failed)}`);

        const answer = lastEvents.find(event =>
            event.kind === 'inlay-provider-complete'
            && event.uri === document.uri.toString()
            && event.version === document.version
            && event.hints?.some(hint => hint.label === expectedLabel)
        );
        if (answer) {
            return answer;
        }
        await new Promise(resolve => setTimeout(resolve, 20));
    }

    assert.fail(
        `VS Code did not request the expected ${expectedLabel} hint for ${document.uri} version ${document.version}: ${JSON.stringify(lastEvents)}`
    );
}

async function analysisStatus(): Promise<AnalysisPublicationStatus | undefined> {
    return vscode.commands.executeCommand<AnalysisPublicationStatus>('telos.inspectAnalysisStatus');
}

/**
 * The first source update starts a cold compiler-owned Universe session in the
 * debug language server. Wait for publication explicitly: a live LSP client
 * and syntax-word completions do not imply a canonical semantic snapshot.
 * This is a correctness gate, not an assertion on compiler startup latency.
 */
async function exactSourcePublished(document: vscode.TextDocument): Promise<boolean> {
    return (await vscode.commands.executeCommand<boolean>(
        'telos.inspectExactSourcePublication',
        document.uri,
        document.getText()
    )) ?? false;
}

async function awaitSemanticPublication(previousGeneration: number, document: vscode.TextDocument): Promise<number> {
    const deadline = Date.now() + 180_000;
    let last: AnalysisPublicationStatus | undefined;
    let exact = false;
    while (Date.now() < deadline) {
        last = await analysisStatus();
        if (last?.phase === 'error') {
            assert.fail(`Telos analysis failed: ${JSON.stringify(last)}`);
        }
        if (last?.phase === 'ready' && last.complete && last.generation !== undefined
            && last.generation > previousGeneration && (last.analyzedFiles ?? 0) > 0) {
            exact = await exactSourcePublished(document);
            if (exact) {
                return last.generation;
            }
        }
        await new Promise(resolve => setTimeout(resolve, 250));
    }
    assert.fail(
        `Canonical semantic publication never contained the exact source for ${document.uri}: ${JSON.stringify({ status: last, exactSourcePublished: exact, diagnostics: vscode.languages.getDiagnostics(document.uri).map(diagnostic => diagnostic.message) })}`
    );
}

async function completionLabels(
    document: vscode.TextDocument,
    receiverNeedle: string,
    predicate?: (labels: string[]) => boolean
): Promise<string[]> {
    const offset = document.getText().indexOf(receiverNeedle);
    assert.ok(offset >= 0, `needle not found: ${receiverNeedle}`);

    // receiverNeedle includes its trailing dot.
    const position = document.positionAt(offset + receiverNeedle.length);

    let lastLabels: string[] = [];
    for (let attempt = 0; attempt < 250; attempt++) {
        const list = await vscode.commands.executeCommand<vscode.CompletionList>(
            'vscode.executeCompletionItemProvider',
            document.uri,
            position,
            '.'
        );
        if (list && list.items.length > 0) {
            lastLabels = list.items.map(item => typeof item.label === 'string' ? item.label : item.label.label);
            if (!predicate || predicate(lastLabels)) {
                return lastLabels;
            }
        }
        await new Promise(resolve => setTimeout(resolve, 100));
    }

    if (predicate && !predicate(lastLabels)) {
        const status = await vscode.commands.executeCommand('telos.inspectAnalysisStatus');
        console.error(
            `Telos completion remained unresolved: ${JSON.stringify({ needle: receiverNeedle, labels: lastLabels, status, diagnostics: vscode.languages.getDiagnostics(document.uri).map(diagnostic => diagnostic.message) })}`
        );
    }
    return lastLabels;
}

suite('Telos LSP extension E2E', function () {
    // Completion probes deliberately poll for semantic publication; Mocha's
    // default two-second limit expires before this contract can be observed.
    this.timeout(240_000);
    let tempDir: string;
    let selectedServer: { path: string; sha256: string };

    suiteSetup(async () => {
        // Validate the requested executable before explicitly activating the
        // extension, so a stale or missing measurement binary fails at setup.
        selectedServer = pinnedLspBinary();
        recordLspBinary('selected-before-activation', selectedServer);

        // Configure before opening any .telos document so extension activation
        // observes the test server path.
        await vscode.workspace
            .getConfiguration('telos')
            .update(
                'lsp.serverPath',
                selectedServer.path,
                vscode.ConfigurationTarget.Global
            );

        await vscode.workspace
            .getConfiguration('editor')
            .update('inlayHints.enabled', 'on', vscode.ConfigurationTarget.Global);

        await vscode.workspace
            .getConfiguration('telos')
            .update(
                'lsp.enabled',
                true,
                vscode.ConfigurationTarget.Global
            );

        // An open .telos editor alone is not evidence that the language client
        // has completed its asynchronous extension activation.
        const extension = vscode.extensions.getExtension('Telos.telos-vscode');
        assert.ok(extension, 'Telos VS Code extension is not installed');
        await extension.activate();
        await vscode.commands.executeCommand('telos.restartLanguageServer');
        recordLspBinary('after-language-server-restart', selectedServer);

        console.log(`[telos-e2e] runtime: ${JSON.stringify({
            vscode: vscode.version,
            platform: process.platform,
            architecture: process.arch,
            extensionVersion: extension.packageJSON.version,
            analysisMode: vscode.workspace.getConfiguration('telos').get('analysis.mode'),
            typeHints: vscode.workspace.getConfiguration('telos').get('inlayHints.types'),
            suppressObvious: vscode.workspace.getConfiguration('telos').get('inlayHints.suppressObvious'),
            editorInlayHints: vscode.workspace.getConfiguration('editor').get('inlayHints.enabled'),
        })}`);

        // The runner opened a project workspace before LSP initialization.
        // Match the direct LSP harness's canonical project-ownership model.
        const folders = vscode.workspace.workspaceFolders;
        assert.ok(folders && folders.length === 1, 'E2E runner must open one project workspace');
        tempDir = folders[0].uri.fsPath;
        assert.ok(fs.existsSync(path.join(tempDir, '.telos')), 'project workspace must contain .telos');
    });

    test(
        'natural inlay-hint refresh returns the current type after an edit',
        async () => {
            const file = path.join(tempDir, 'hint-latency.telos');
            const original = [
                'class Leaf {',
                '  sample(_ a: Int) -> Int {',
                '    let hintValue = a + 1',
                '    a',
                '  }',
                '}',
                ''
            ].join('\n');
            fs.writeFileSync(file, original);

            const previousGeneration = (await analysisStatus())?.generation ?? -1;
            const document = await vscode.workspace.openTextDocument(file);
            const editor = await vscode.window.showTextDocument(document);
            await awaitSemanticPublication(previousGeneration, document);
            await waitForInlayHint(document, ': Int');

            await vscode.commands.executeCommand('telos.resetTestInlayHintTrace');
            const replacement = original.replace('a + 1', 'a < 1');
            const fullRange = new vscode.Range(
                document.positionAt(0),
                document.positionAt(document.getText().length)
            );
            const applied = await editor.edit(edit => edit.replace(fullRange, replacement));
            assert.ok(applied, 'VS Code rejected the inlay-hint edit');

            const answer = await waitForInlayHint(document, ': Bool');
            const trace = await inlayHintTrace();
            const change = trace.find(event =>
                event.kind === 'document-change'
                && event.uri === document.uri.toString()
                && event.version === document.version
            );
            assert.ok(change, `missing document change mark: ${JSON.stringify(trace)}`);

            const offset = replacement.indexOf('hintValue =');
            const expectedPosition = document.positionAt(offset + 'hintValue'.length);
            const boolHint = answer.hints?.find(hint => hint.label === ': Bool');
            assert.ok(boolHint, `missing Bool hint in provider result: ${JSON.stringify(answer)}`);
            assert.deepStrictEqual(
                { line: boolHint.line, character: boolHint.character },
                { line: expectedPosition.line, character: expectedPosition.character },
                'the hint must follow the current binding position'
            );

            const staleAnswer = trace.find(event =>
                event.kind === 'inlay-provider-complete'
                && event.uri === document.uri.toString()
                && event.version === document.version
                && event.hints?.some(hint => hint.label === ': Int')
            );
            assert.ok(!staleAnswer, `current document version received a stale Int hint: ${JSON.stringify(staleAnswer)}`);

            const latencyMs = Number(BigInt(answer.monoNs) - BigInt(change.monoNs)) / 1_000_000;
            console.log(`[telos-e2e] provider-result: ${JSON.stringify({
                uri: document.uri.toString(),
                version: document.version,
                sourceHash: createHash('sha256').update(replacement).digest('hex'),
                from: ': Int',
                to: ': Bool',
                position: { line: boolHint.line, character: boolHint.character },
                documentChangeToProviderResultMs: latencyMs,
                trace: trace.map(event => ({ kind: event.kind, version: event.version, monoNs: event.monoNs, hints: event.hints })),
            })}`);
        }
    );

    test(
        'declared and inherited members reach VS Code completion',
        async () => {
            const source = [
                'base class Animal {',
                '  move() -> Unit {}',
                '}',
                '',
                'class Dog is Animal {',
                '  bark() -> Unit {}',
                '}',
                '',
                'let dog = Dog()',
                'dog.bark()',
                ''
            ].join('\n');

            const file = path.join(tempDir, 'completion.telos');
            fs.writeFileSync(file, source);

            const previousGeneration = (await analysisStatus())?.generation ?? -1;
            const document =
                await vscode.workspace.openTextDocument(file);
            await vscode.window.showTextDocument(document);
            await awaitSemanticPublication(previousGeneration, document);

            const labels =
                await completionLabels(
                    document,
                    'dog.',
                    labels => labels.includes('bark()') && labels.includes('move()')
                );

            assert.ok(
                labels.includes('bark()'),
                `missing declared member: ${labels}`
            );
            assert.ok(
                labels.includes('move()'),
                `missing inherited member: ${labels}`
            );
        }
    );

    test(
        'live edit changes completion without restarting extension',
        async () => {
            const file = path.join(tempDir, 'live-edit.telos');
            fs.writeFileSync(
                file,
                [
                    'class Cat {',
                    '  meow() -> Unit {}',
                    '}',
                    'let value = Cat()',
                    'value.meow()',
                    ''
                ].join('\n')
            );

            const previousGeneration = (await analysisStatus())?.generation ?? -1;
            const document =
                await vscode.workspace.openTextDocument(file);
            const editor =
                await vscode.window.showTextDocument(document);
            await awaitSemanticPublication(previousGeneration, document);

            let labels =
                await completionLabels(
                    document,
                    'value.',
                    labels => labels.includes('meow()')
                );
            assert.ok(
                labels.includes('meow()'),
                `initial Cat completion missing: ${labels}`
            );

            const replacement = [
                'class Dog {',
                '  bark() -> Unit {}',
                '}',
                'let value = Dog()',
                'value.bark()',
                ''
            ].join('\n');

            const fullRange = new vscode.Range(
                document.positionAt(0),
                document.positionAt(
                    document.getText().length
                )
            );

            const beforeEditGeneration = (await analysisStatus())?.generation ?? -1;
            const applied = await editor.edit(edit => {
                edit.replace(fullRange, replacement);
            });
            assert.ok(applied, 'VS Code rejected live-edit replacement');
            await awaitSemanticPublication(beforeEditGeneration, document);

            labels =
                await completionLabels(
                    document,
                    'value.',
                    labels => labels.includes('bark()') && !labels.includes('meow()')
                );

            assert.ok(
                labels.includes('bark()'),
                `updated Dog completion missing: ${labels}`
            );
            assert.ok(
                !labels.includes('meow()'),
                `stale Cat completion survived didChange: ${labels}`
            );
        }
    );
});
