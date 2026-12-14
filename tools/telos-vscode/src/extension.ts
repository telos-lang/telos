import { commands, ExtensionContext, OutputChannel, TextDocumentContentProvider, Uri, window, workspace } from "vscode"
import { existsSync } from "node:fs"
import { join } from "node:path"
import { registerRunFile } from "./run"
import { LanguageClient, LanguageClientOptions, ServerOptions, TransportKind } from "vscode-languageclient/node"
import { AnalysisStatusBarController } from "./analysisStatus"

/**
 * The running `telos-lsp` client, if `telos.lsp.enabled` is `true`
 * (the default — U-LSP's 5 stages have superseded every TS provider this
 * extension used to carry: `diagnostics.ts`, `completions.ts`, `context.ts`,
 * `hover.ts`, all deleted; the regex TextMate grammar is now a fallback-only
 * colorizer, layered under by `textDocument/semanticTokens/full` whenever
 * the client is running).
 *
 * `undefined` when the flag is set `false` — an escape hatch with no TS
 * fallback left to degrade to (ADR-0056 §6 end state): a user who disables
 * the flag gets no diagnostics/completion/hover/go-to-def, just syntax
 * highlighting from the grammar.
 */
let lspClient: LanguageClient | undefined
let lspOutput: OutputChannel | undefined

interface TestInlayHintTraceEvent {
    kind: string
    monoNs: string
    uri?: string
    version?: number
    range?: { start: { line: number; character: number }; end: { line: number; character: number } }
    hints?: { label: string; line: number; character: number }[]
    error?: string
}

const testInlayHintTrace: TestInlayHintTraceEvent[] = []

function recordTestInlayHintTrace(event: Omit<TestInlayHintTraceEvent, "monoNs">): void {
    if (process.env.TELOS_TEST_LSP_TRACE !== "1") {
        return
    }

    testInlayHintTrace.push({ ...event, monoNs: process.hrtime.bigint().toString() })
}

export interface LspClientLifecycleHandle {
    /** Optional for test doubles. Real LanguageClient instances start asynchronously. */
    start?(): Promise<void>
    stop(): Promise<void>
    dispose(): void
}

interface LspClientLifecycleOptions<T extends LspClientLifecycleHandle> {
    getClient(): T | undefined
    setClient(client: T | undefined): void
    isEnabled(): boolean
    start(): T
    log(message: string): void
}

export interface LspClientLifecycle<T extends LspClientLifecycleHandle> {
    startIfEnabled(): Promise<void>
    restart(): Promise<void>
    stop(): Promise<void>
    dispose(): void
}

/** Serializes client replacement and makes failed graceful shutdown recoverable. */
export function createLspClientLifecycle<T extends LspClientLifecycleHandle>(
    options: LspClientLifecycleOptions<T>
): LspClientLifecycle<T> {
    let transition: Promise<void> = Promise.resolve()

    const stopCurrent = async (): Promise<void> => {
        const previous = options.getClient()
        options.setClient(undefined)
        if (!previous) {
            return
        }

        try {
            await previous.stop()
        } catch (error) {
            options.log(`Language server stop failed; disposing client: ${String(error)}`)
        } finally {
            previous.dispose()
        }
    }

    const startNext = async (): Promise<void> => {
        const client = options.start()
        options.setClient(client)
        try {
            // Serialize start completion with subsequent stop/restart requests.
            // Calling stop() while a LanguageClient is still starting fails and
            // disposing it then invalidates its in-flight start continuation.
            await client.start?.()
        } catch (error) {
            if (options.getClient() === client) {
                options.setClient(undefined)
            }
            client.dispose()
            options.log(`Language server startup failed: ${String(error)}`)
            throw error
        }
    }

    const enqueue = (operation: () => Promise<void>): Promise<void> => {
        const result = transition.then(operation, operation)
        transition = result.catch(() => undefined)
        return result
    }

    return {
        startIfEnabled: () => enqueue(async () => {
            if (options.isEnabled() && !options.getClient()) {
                await startNext()
            }
        }),
        restart: () => enqueue(async () => {
            await stopCurrent()
            if (options.isEnabled()) {
                await startNext()
            }
        }),
        stop: () => enqueue(stopCurrent),
        dispose: () => {
            const previous = options.getClient()
            options.setClient(undefined)
            previous?.dispose()
        }
    }
}

/**
 * Resolves the `telos-lsp` server binary the same way `run.ts` resolves
 * the `telos` CLI: reads the `telos.lsp.serverPath` setting, defaulting
 * to `"telos-lsp"` resolved on `$PATH`.
 */
function getLspServerPath(context: ExtensionContext): string {
    const configured = workspace.getConfiguration("telos").get<string>("lsp.serverPath", "").trim()
    if (configured) {
        return configured
    }

    const executable = process.platform === "win32" ? "telos-lsp.exe" : "telos-lsp"
    const bundled = join(context.extensionPath, "server", `${process.platform}-${process.arch}`, executable)
    return existsSync(bundled) ? bundled : "telos-lsp"
}

function readInitializationOptions() {
    const config = workspace.getConfiguration("telos")
    return {
        telos: {
            analysis: {
                mode: config.get<string>("analysis.mode", "local"),
                exclude: config.get<string[]>("analysis.exclude", []),
                logLevel: config.get<string>("analysis.logLevel", "info")
            },
            inlayHints: {
                types: config.get<string>("inlayHints.types", "stable"),
                suppressObvious: config.get<boolean>("inlayHints.suppressObvious", true)
            }
        }
    }
}

let statusBarController: AnalysisStatusBarController | undefined

/**
 * Constructs and starts the `vscode-languageclient` `LanguageClient` that
 * spawns `telos-lsp` over stdio and registers it for `.telos` documents.
 */
function startLspClient(context: ExtensionContext): LanguageClient {
    const command = getLspServerPath(context)

    const serverOptions: ServerOptions = {
        run: { command, transport: TransportKind.stdio },
        debug: { command, transport: TransportKind.stdio }
    }

    const clientOptions: LanguageClientOptions = {
        documentSelector: [{ scheme: "file", language: "telos" }],
        initializationOptions: readInitializationOptions(),
        outputChannel: lspOutput,
        middleware: {
            provideInlayHints: async (document, range, token, next) => {
                if (process.env.TELOS_TEST_LSP_TRACE !== "1") {
                    return next(document, range, token)
                }

                const request = {
                    uri: document.uri.toString(),
                    version: document.version,
                    range: {
                        start: { line: range.start.line, character: range.start.character },
                        end: { line: range.end.line, character: range.end.character }
                    }
                }
                recordTestInlayHintTrace({ kind: "inlay-provider-start", ...request })

                try {
                    const hints = await next(document, range, token)
                    recordTestInlayHintTrace({
                        kind: "inlay-provider-complete",
                        ...request,
                        hints: (hints ?? []).map(hint => ({
                            label: typeof hint.label === "string" ? hint.label : hint.label.map(part => part.value).join(""),
                            line: hint.position.line,
                            character: hint.position.character
                        }))
                    })
                    return hints
                } catch (error) {
                    recordTestInlayHintTrace({ kind: "inlay-provider-error", ...request, error: String(error) })
                    throw error
                }
            }
        },
        synchronize: {
            configurationSection: "telos",
            fileEvents: workspace.createFileSystemWatcher("**/*.telos")
        }
    }

    const client = new LanguageClient("telosLsp", "Telos Language Server", serverOptions, clientOptions)

    client.onNotification("telos/analysisLog", (event: AnalysisLogEvent) => {
        if (shouldShowAnalysisLog(event.level)) {
            lspOutput?.appendLine(formatAnalysisLog(event))
        }
    })

    if (statusBarController) {
        statusBarController.attach(client)
    }

    // The lifecycle coordinator awaits start() before allowing a replacement.
    return client
}

export type AnalysisLogLevel = "error" | "info" | "verbose"

export interface AnalysisLogEvent {
    session: number
    sequence: number
    level: AnalysisLogLevel
    phase: string
    event: string
    message?: string
    durationMs?: number
    generation?: number
}

function shouldShowAnalysisLog(level: AnalysisLogLevel): boolean {
    const configured = workspace.getConfiguration("telos").get<AnalysisLogLevel>("analysis.logLevel", "info")
    const rank: Record<AnalysisLogLevel, number> = { error: 0, info: 1, verbose: 2 }
    return rank[level] <= rank[configured]
}

export function formatAnalysisLog(event: AnalysisLogEvent): string {
    const details = [
        event.message,
        event.durationMs === undefined ? undefined : `${event.durationMs}ms`,
        event.generation === undefined ? undefined : `generation=${event.generation}`
    ].filter(Boolean).join(" · ")
    return `[${event.level}] ${event.event} (session=${event.session}, sequence=${event.sequence}, phase=${event.phase})${details ? ` — ${details}` : ""}`
}

function ensureLspClientLifecycle(context: ExtensionContext): LspClientLifecycle<LanguageClient> {
    if (!lspLifecycle) {
        lspLifecycle = createLspClientLifecycle({
            getClient: () => lspClient,
            setClient: client => { lspClient = client },
            isEnabled: () => workspace.getConfiguration("telos").get<boolean>("lsp.enabled", true),
            start: () => startLspClient(context),
            log: message => lspOutput?.appendLine(message)
        })
        context.subscriptions.push(lspLifecycle)
    }
    return lspLifecycle
}

let lspLifecycle: LspClientLifecycle<LanguageClient> | undefined

/** Stops the previous client even when graceful shutdown fails, then starts a replacement. */
export function restartLspClient(context: ExtensionContext): Promise<void> {
    return ensureLspClientLifecycle(context).restart()
}

export function activate(context: ExtensionContext) {
    registerRunFile(context)

    lspOutput = window.createOutputChannel("Telos Language Server")
    context.subscriptions.push(lspOutput)

    const virtualSourceProvider: TextDocumentContentProvider = {
        provideTextDocumentContent: async (uri: Uri): Promise<string> => {
            if (!lspClient) {
                return ""
            }
            try {
                return await lspClient.sendRequest<string | null>("telos/sourceText", { uri: uri.toString() }) ?? ""
            } catch (error) {
                lspOutput?.appendLine(`Virtual source request failed: ${String(error)}`)
                return ""
            }
        }
    }
    context.subscriptions.push(workspace.registerTextDocumentContentProvider("telos", virtualSourceProvider))

    statusBarController = new AnalysisStatusBarController()
    context.subscriptions.push(statusBarController)

    ensureLspClientLifecycle(context)

    context.subscriptions.push(commands.registerCommand("telos.restartLanguageServer", async () => {
        await restartLspClient(context)
    }))
    context.subscriptions.push(commands.registerCommand("telos.showLanguageServerOutput", () => lspOutput?.show()))
    context.subscriptions.push(commands.registerCommand("telos.showAnalysisStatus", async () => {
        await statusBarController?.showStatusPopover()
    }))
    // Read-only analysis observability for external editor tests and tooling.
    context.subscriptions.push(commands.registerCommand("telos.inspectAnalysisStatus", () => statusBarController?.getLastStatus()))
    if (process.env.TELOS_TEST_LSP_TRACE === "1") {
        context.subscriptions.push(workspace.onDidChangeTextDocument(event => {
            if (event.document.languageId !== "telos") {
                return
            }
            recordTestInlayHintTrace({
                kind: "document-change",
                uri: event.document.uri.toString(),
                version: event.document.version
            })
        }))
        context.subscriptions.push(commands.registerCommand("telos.inspectTestInlayHintTrace", () => [...testInlayHintTrace]))
        context.subscriptions.push(commands.registerCommand("telos.resetTestInlayHintTrace", () => {
            testInlayHintTrace.length = 0
        }))
    }
    context.subscriptions.push(commands.registerCommand(
        "telos.inspectExactSourcePublication",
        async (uri: Uri, text: string): Promise<boolean> => {
            if (!lspClient) {
                return false
            }
            return lspClient.sendRequest<boolean>("telos/exactSourcePublished", {
                uri: uri.toString(),
                text
            })
        }
    ))
    context.subscriptions.push(workspace.onDidChangeConfiguration(async event => {
        if (event.affectsConfiguration("telos.lsp.enabled") || event.affectsConfiguration("telos.lsp.serverPath")) {
            await restartLspClient(context)
        }
    }))

    void ensureLspClientLifecycle(context).startIfEnabled().catch(error => {
        lspOutput?.appendLine(`Initial language server startup failed: ${String(error)}`)
    })
}

export function deactivate(): Thenable<void> | undefined {
    return lspLifecycle?.stop()
}
