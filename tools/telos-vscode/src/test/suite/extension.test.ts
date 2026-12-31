import * as assert from 'assert'
import * as vscode from 'vscode'
import {
    buildOnEnterRules,
    createLspClientLifecycle,
    LspClientLifecycleHandle,
    mergeWatcherExcludes,
    readInitializationOptions,
    resolveLspServerPath
} from '../../extension'

function fakeClient(stop: () => Promise<void>): LspClientLifecycleHandle & { disposeCalls: number } {
    return {
        stop,
        disposeCalls: 0,
        dispose() {
            this.disposeCalls += 1
        }
    }
}

suite('Telos extension', () => {
    suiteSetup(async () => {
        const extension = vscode.extensions.all.find(candidate => candidate.packageJSON.name === 'telos-vscode')
        assert.ok(extension, 'Telos extension must be installed for integration tests')
        await extension.activate()
    })

    test('registers language-server lifecycle commands', async () => {
        const commands = await vscode.commands.getCommands(true)
        assert.ok(commands.includes('telos.restartLanguageServer'))
        assert.ok(commands.includes('telos.showLanguageServerOutput'))
        assert.ok(commands.includes('telos.toggleParameterHints'))
        assert.ok(commands.includes('telos.toggleRouteArmHints'))
        assert.ok(commands.includes('telos.toggleXRayMode'))
        assert.ok(commands.includes('telos.showServerStats'))
    })

    test('contributes standard LSP inlay-hint settings', () => {
        const configuration = vscode.workspace.getConfiguration('telos')
        assert.strictEqual(configuration.get<string>('inlayHints.types'), 'stable')
        assert.strictEqual(configuration.get<boolean>('inlayHints.suppressObvious'), true)
        assert.strictEqual(configuration.get<boolean>('completion.showOperators'), false)
        assert.strictEqual(configuration.get<string>('completion.callable.snippets'), 'fill_arguments')
        assert.deepStrictEqual(configuration.get<string[]>('completion.excludedModules'), [])
        assert.strictEqual(configuration.get<boolean>('inlayHints.returnTypes'), false)
        assert.strictEqual(configuration.get<string>('inlayHints.parameterNames'), 'literals')
        assert.strictEqual(configuration.get<boolean>('inlayHints.chainingHints'), false)
        assert.strictEqual(configuration.get<boolean>('inlayHints.routeArm'), false)
        assert.strictEqual(configuration.get<number>('inlayHints.maxLength'), 25)
        assert.strictEqual(configuration.get<boolean>('inlayHints.hideNamedConstructor'), false)
        assert.strictEqual(configuration.get<number>('hover.maxSubstitutionLength'), 32)
        assert.strictEqual(configuration.get<number>('hover.maxRouteArms'), 6)
    })

    test('resolveLspServerPath enforces precedence order', () => {
        const existing = new Set<string>()
        const base = {
            extensionPath: '/repo/tools/telos-vscode',
            workspaceRoots: ['/repo'],
            platform: 'darwin' as NodeJS.Platform,
            arch: 'arm64',
            fileExists: (p: string) => existing.has(p)
        }

        // 4. Fallback to PATH
        assert.strictEqual(resolveLspServerPath(base), 'telos-lsp')

        // 3c. debug build
        existing.add('/repo/target/debug/telos-lsp')
        assert.strictEqual(resolveLspServerPath(base), '/repo/target/debug/telos-lsp')

        // 3b. release beats debug
        existing.add('/repo/target/release/telos-lsp')
        assert.strictEqual(resolveLspServerPath(base), '/repo/target/release/telos-lsp')

        // 3a. release-fast beats release
        existing.add('/repo/target/release-fast/telos-lsp')
        assert.strictEqual(resolveLspServerPath(base), '/repo/target/release-fast/telos-lsp')

        // 2. bundled beats local target builds
        existing.add('/repo/tools/telos-vscode/server/darwin-arm64/telos-lsp')
        assert.strictEqual(
            resolveLspServerPath(base),
            '/repo/tools/telos-vscode/server/darwin-arm64/telos-lsp'
        )

        // 1. explicit setting beats everything
        assert.strictEqual(
            resolveLspServerPath({ ...base, configured: '  /custom/telos-lsp  ' }),
            '/custom/telos-lsp'
        )
    })

    test('buildOnEnterRules handles doc and block comments', () => {
        const rules = buildOnEnterRules()
        assert.strictEqual(rules.length, 7)

        const [docLine, modDocLine, blockEmpty, blockOpen, blockCont, blockClose, blockSingleClose] = rules
        assert.ok(docLine.beforeText.test('  /// hello'))
        assert.strictEqual(docLine.action.appendText, '/// ')

        assert.ok(modDocLine.beforeText.test('//! module doc'))
        assert.strictEqual(modDocLine.action.appendText, '//! ')

        assert.ok(blockEmpty.beforeText.test('/**'))
        assert.ok(blockEmpty.afterText?.test(' */'))
        assert.strictEqual(blockEmpty.action.indentAction, vscode.IndentAction.IndentOutdent)
        assert.strictEqual(blockEmpty.action.appendText, ' * ')

        assert.ok(blockOpen.beforeText.test('  /** summary'))
        assert.strictEqual(blockOpen.action.appendText, ' * ')

        assert.ok(blockCont.beforeText.test(' * line'))
        assert.ok(blockCont.previousLineText?.test(' /**'))
        assert.strictEqual(blockCont.action.appendText, '* ')

        assert.ok(blockClose.beforeText.test(' */'))
        assert.strictEqual(blockClose.action.removeText, 1)

        assert.ok(blockSingleClose.beforeText.test(' * end */'))
        assert.strictEqual(blockSingleClose.action.removeText, 1)
    })

    test('mergeWatcherExcludes preserves user entries and adds Telos defaults', () => {
        const first = mergeWatcherExcludes({ '**/.custom/**': true, '**/keep-false/**': false })
        assert.strictEqual(first.changed, true)
        assert.deepStrictEqual(first.next, {
            '**/.custom/**': true,
            '**/keep-false/**': false,
            '**/target/**': true,
            '**/.telos/**': true
        })

        const second = mergeWatcherExcludes(first.next)
        assert.strictEqual(second.changed, false)
    })

    test('readInitializationOptions returns complete Wave 5 capability shape', () => {
        const values = new Map<string, unknown>([
            ['completion.showOperators', true],
            ['inlayHints.parameterNames', 'all'],
            ['hover.maxRouteArms', 10]
        ])
        const init = readInitializationOptions({
            get: <T>(section: string, defaultValue: T): T =>
                values.has(section) ? (values.get(section) as T) : defaultValue
        })

        assert.strictEqual(init.telos.completion.showOperators, true)
        assert.strictEqual(init.telos.completion.callable.snippets, 'fill_arguments')
        assert.deepStrictEqual(init.telos.completion.excludedModules, [])
        assert.strictEqual(init.telos.inlayHints.parameterNames, 'all')
        assert.strictEqual(init.telos.inlayHints.suppressObvious, true)
        assert.strictEqual(init.telos.hover.maxSubstitutionLength, 32)
        assert.strictEqual(init.telos.hover.maxRouteArms, 10)
        assert.strictEqual(init.telos.hover.verbosity, false)
        assert.strictEqual(init.telos.isVirtualDocumentSupported, true)
        assert.deepStrictEqual(init.telos.clientCommands, [
            'editor.action.triggerParameterHints',
            'editor.action.triggerSuggest'
        ])
    })

    test('starts replacement after stop failure while enabled', async () => {
        let enabled = true
        const oldClient = fakeClient(() => Promise.reject(new Error('shutdown failed')))
        let current: LspClientLifecycleHandle | undefined = oldClient
        const replacement = fakeClient(async () => undefined)
        const logs: string[] = []
        let starts = 0
        const lifecycle = createLspClientLifecycle({
            getClient: () => current,
            setClient: client => { current = client },
            isEnabled: () => enabled,
            start: () => {
                starts += 1
                return replacement
            },
            log: message => logs.push(message)
        })

        await lifecycle.restart()

        assert.strictEqual(starts, 1)
        assert.strictEqual(current, replacement)
        assert.strictEqual(oldClient.disposeCalls, 1)
        assert.strictEqual(replacement.disposeCalls, 0)
        assert.ok(logs.some(message => message.includes('shutdown failed')))
        enabled = false
    })

    test('serializes overlapping restarts and disposes each replaced client', async () => {
        let resolveStop: (() => void) | undefined
        let current: (LspClientLifecycleHandle & { disposeCalls: number }) | undefined = fakeClient(
            () => new Promise<void>(resolve => { resolveStop = resolve })
        )
        const replacement = fakeClient(async () => undefined)
        const finalClient = fakeClient(async () => undefined)
        const clients = [replacement, finalClient]
        let starts = 0
        const lifecycle = createLspClientLifecycle({
            getClient: () => current,
            setClient: client => { current = client as typeof current },
            isEnabled: () => true,
            start: () => clients[starts++],
            log: () => undefined
        })

        const firstRestart = lifecycle.restart()
        const secondRestart = lifecycle.restart()
        await Promise.resolve()
        assert.strictEqual(starts, 0)
        resolveStop?.()
        await Promise.all([firstRestart, secondRestart])

        assert.strictEqual(starts, 2)
        assert.strictEqual(current, finalClient)
        assert.strictEqual((current === finalClient ? replacement : undefined)?.disposeCalls, 1)
    })

    test('waits for asynchronous language-client startup before restarting', async () => {
        let finishStart: (() => void) | undefined
        let isStarting = false
        let stopCalls = 0
        let disposeCalls = 0
        const initial: LspClientLifecycleHandle = {
            start: () => {
                isStarting = true
                return new Promise<void>(resolve => {
                    finishStart = () => {
                        isStarting = false
                        resolve()
                    }
                })
            },
            stop: async () => {
                assert.strictEqual(isStarting, false, 'stop must not race an in-flight start')
                stopCalls += 1
            },
            dispose: () => { disposeCalls += 1 }
        }
        const replacement = fakeClient(async () => undefined)
        let current: LspClientLifecycleHandle | undefined
        let starts = 0
        const lifecycle = createLspClientLifecycle({
            getClient: () => current,
            setClient: client => { current = client },
            isEnabled: () => true,
            start: () => starts++ === 0 ? initial : replacement,
            log: () => undefined
        })
        const firstStart = lifecycle.startIfEnabled()
        await Promise.resolve()
        await Promise.resolve()
        assert.ok(finishStart, 'startup must have begun')
        const restart = lifecycle.restart()
        assert.strictEqual(stopCalls, 0, 'restart must queue behind pending startup')
        finishStart()
        await Promise.all([firstStart, restart])
        assert.strictEqual(stopCalls, 1)
        assert.strictEqual(disposeCalls, 1)
        assert.strictEqual(current, replacement)
    })

    test('failed asynchronous startup disposes only its client and remains retryable', async () => {
        let disposeCalls = 0
        const failed: LspClientLifecycleHandle = {
            start: async () => { throw new Error('startup rejected') },
            stop: async () => undefined,
            dispose: () => { disposeCalls += 1 }
        }
        const replacement = fakeClient(async () => undefined)
        let current: LspClientLifecycleHandle | undefined
        let attempts = 0
        const logs: string[] = []
        const lifecycle = createLspClientLifecycle({
            getClient: () => current,
            setClient: client => { current = client },
            isEnabled: () => true,
            start: () => attempts++ === 0 ? failed : replacement,
            log: message => logs.push(message)
        })
        await assert.rejects(lifecycle.startIfEnabled(), /startup rejected/)
        assert.strictEqual(current, undefined)
        assert.strictEqual(disposeCalls, 1)
        await lifecycle.startIfEnabled()
        assert.strictEqual(current, replacement)
        assert.strictEqual(replacement.disposeCalls, 0)
        assert.ok(logs.some(message => message.includes('startup rejected')))
    })
})
