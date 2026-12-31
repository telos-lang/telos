import {
    commands,
    ConfigurationTarget,
    EventEmitter,
    ExtensionContext,
    IndentAction,
    languages,
    OnEnterRule,
    OutputChannel,
    TextDocument,
    TextDocumentContentProvider,
    Uri,
    window,
    workspace
} from "vscode"
import { existsSync, statSync } from "node:fs"
import { isAbsolute, join, resolve } from "node:path"
import { registerRunFile } from "./run"
import {
    Hover as LspHover,
    LanguageClient,
    LanguageClientOptions,
    ServerOptions,
    TransportKind
} from "vscode-languageclient/node"
import { AnalysisStatusBarController } from "./analysisStatus"

/**
 * The running `telos-lsp` client, if `telos.lsp.enabled` is `true`.
 *
 * `undefined` when the flag is set `false` — an escape hatch with no TS
 * fallback left to degrade to: a user who disables the flag gets no
 * diagnostics/completion/hover/go-to-def, just syntax highlighting from
 * the TextMate grammar.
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
    onStarted?(): void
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
            options.onStarted?.()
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
 * Builds programmatic `onEnterRules` for Telos doc comments:
 * 1. `///` doc-comment continuation
 * 2. `//!` module doc-comment continuation
 * 3. 5-rule `/* * *\/` block doc-comment suite (Metals + TypeScript pattern)
 */
export function buildOnEnterRules(): OnEnterRule[] {
    return [
        {
            // /// ...| -> continue with "/// "
            beforeText: /^\s*\/\/\/.*$/,
            action: { indentAction: IndentAction.None, appendText: "/// " }
        },
        {
            // //! ...| -> continue with "//! "
            beforeText: /^\s*\/\/!.*$/,
            action: { indentAction: IndentAction.None, appendText: "//! " }
        },
        {
            // /** | */ -> indent and insert " * ", keeping closing " */" below
            beforeText: /^\s*\/\*\*(?!\/)([^\*]|\*(?!\/))*$/,
            afterText: /^\s*\*\/$/,
            action: { indentAction: IndentAction.IndentOutdent, appendText: " * " }
        },
        {
            // /** ...| -> continue doc comment with " * "
            beforeText: /^\s*\/\*\*(?!\/)([^\*]|\*(?!\/))*$/,
            action: { indentAction: IndentAction.None, appendText: " * " }
        },
        {
            // * ...| -> continue interior doc comment line with "* "
            beforeText: /^(\t|[ ])*[ ]\*([ ]([^\*]|\*(?!\/))*)?$/,
            previousLineText: /^\s*(\/\*\*|\*(?!\/))/,
            action: { indentAction: IndentAction.None, appendText: "* " }
        },
        {
            // */| -> dedent one space after closing block comment
            beforeText: /^(\t|[ ])*[ ]\*\/\s*$/,
            action: { indentAction: IndentAction.None, removeText: 1 }
        },
        {
            // * ... */| -> dedent one space after single-line closing block comment
            beforeText: /^(\t|[ ])*[ ]\*[^/]*\*\/\s*$/,
            action: { indentAction: IndentAction.None, removeText: 1 }
        }
    ]
}

const DEFAULT_WATCHER_EXCLUDES = ["**/target/**", "**/.telos/**"] as const

/** Merges Telos default `files.watcherExclude` globs without clobbering user entries. */
export function mergeWatcherExcludes(
    current: Record<string, boolean> | undefined
): { next: Record<string, boolean>; changed: boolean } {
    const next: Record<string, boolean> = { ...(current ?? {}) }
    let changed = false
    for (const pattern of DEFAULT_WATCHER_EXCLUDES) {
        if (next[pattern] !== true) {
            next[pattern] = true
            changed = true
        }
    }
    return { next, changed }
}

async function ensureWatcherExcludes(): Promise<void> {
    if (!workspace.workspaceFolders?.length) {
        return
    }
    try {
        const filesConfig = workspace.getConfiguration("files")
        const inspected = filesConfig.inspect<Record<string, boolean>>("watcherExclude")
        const { next, changed } = mergeWatcherExcludes(inspected?.workspaceValue)
        if (changed) {
            await filesConfig.update("watcherExclude", next, ConfigurationTarget.Workspace)
        }
    } catch (error) {
        lspOutput?.appendLine(`Unable to update files.watcherExclude: ${String(error)}`)
    }
}

export interface ResolveLspServerPathOptions {
    configured?: string
    extensionPath: string
    workspaceRoots?: string[]
    platform?: NodeJS.Platform
    arch?: string
    fileExists?: (path: string) => boolean
}

/**
 * Resolves the `telos-lsp` binary path with strict precedence:
 * 1. Explicit `telos.lsp.serverPath`
 * 2. Bundled `server/<platform>-<arch>/telos-lsp`
 * 3. Local dev workspace builds (`release-fast`, `release`, `debug`)
 * 4. `"telos-lsp"` on `$PATH`
 */
export function resolveLspServerPath(options: ResolveLspServerPathOptions): string {
    const configured = (options.configured ?? "").trim()
    if (configured) {
        return configured
    }

    const platform = options.platform ?? process.platform
    const arch = options.arch ?? process.arch
    const fileExists = options.fileExists ?? existsSync
    const executable = platform === "win32" ? "telos-lsp.exe" : "telos-lsp"

    const bundled = join(options.extensionPath, "server", `${platform}-${arch}`, executable)
    if (fileExists(bundled)) {
        return bundled
    }

    const candidateRoots = [
        ...(options.workspaceRoots ?? []),
        resolve(options.extensionPath, "..", "..")
    ]
    const profiles = ["release-fast", "release", "debug"]
    for (const root of candidateRoots) {
        for (const profile of profiles) {
            const candidate = join(root, "target", profile, executable)
            if (fileExists(candidate)) {
                return candidate
            }
        }
    }

    return "telos-lsp"
}

function getLspServerPath(context: ExtensionContext): string {
    const configured = workspace.getConfiguration("telos").get<string>("lsp.serverPath", "")
    const resolved = resolveLspServerPath({
        configured,
        extensionPath: context.extensionPath,
        workspaceRoots: (workspace.workspaceFolders ?? []).map(folder => folder.uri.fsPath)
    })

    const version = context.extension.packageJSON?.version ?? "unknown"
    const absPath = isAbsolute(resolved) ? resolved : resolved
    let mtimeInfo = "PATH lookup"
    if (existsSync(absPath)) {
        try {
            mtimeInfo = `mtime=${statSync(absPath).mtime.toISOString()}`
        } catch {
            mtimeInfo = "mtime=unavailable"
        }
    }
    lspOutput?.appendLine(`[telos-vscode v${version}] Using telos-lsp: ${absPath} (${mtimeInfo})`)
    return resolved
}

export interface ConfigurationReader {
    get<T>(section: string, defaultValue: T): T
}

export function readInitializationOptions(configOverride?: ConfigurationReader) {
    const config = configOverride ?? workspace.getConfiguration("telos")
    return {
        telos: {
            analysis: {
                mode: config.get<string>("analysis.mode", "local"),
                exclude: config.get<string[]>("analysis.exclude", []),
                logLevel: config.get<string>("analysis.logLevel", "info")
            },
            completion: {
                showOperators: config.get<boolean>("completion.showOperators", false),
                callable: {
                    snippets: config.get<string>("completion.callable.snippets", "fill_arguments")
                },
                excludedModules: config.get<string[]>("completion.excludedModules", [])
            },
            inlayHints: {
                types: config.get<string>("inlayHints.types", "stable"),
                suppressObvious: config.get<boolean>("inlayHints.suppressObvious", true),
                returnTypes: config.get<boolean>("inlayHints.returnTypes", false),
                parameterNames: config.get<string>("inlayHints.parameterNames", "literals"),
                chainingHints: config.get<boolean>("inlayHints.chainingHints", false),
                routeArm: config.get<boolean>("inlayHints.routeArm", false),
                maxLength: config.get<number>("inlayHints.maxLength", 25),
                hideNamedConstructor: config.get<boolean>("inlayHints.hideNamedConstructor", false)
            },
            hover: {
                maxSubstitutionLength: config.get<number>("hover.maxSubstitutionLength", 32),
                maxRouteArms: config.get<number>("hover.maxRouteArms", 6),
                verbosity: false
            },
            isVirtualDocumentSupported: true,
            clientCommands: [
                "editor.action.triggerParameterHints",
                "editor.action.triggerSuggest"
            ]
        }
    }
}

let statusBarController: AnalysisStatusBarController | undefined
let virtualSourceChanged: EventEmitter<Uri> | undefined

function refreshVirtualTelosDocuments(): void {
    if (!virtualSourceChanged) {
        return
    }
    for (const doc of workspace.textDocuments) {
        if (doc.uri.scheme === "telos") {
            virtualSourceChanged.fire(doc.uri)
        }
    }
}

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

    let client: LanguageClient

    const clientOptions: LanguageClientOptions = {
        documentSelector: [
            { scheme: "file", language: "telos" },
            { scheme: "telos", language: "telos" }
        ],
        initializationOptions: readInitializationOptions(),
        outputChannel: lspOutput,
        markdown: { isTrusted: true },
        middleware: {
            provideHover: async (document, position, token, next) => {
                const activeEditor = window.activeTextEditor
                const selection = activeEditor?.selection
                if (
                    activeEditor &&
                    selection &&
                    !selection.isEmpty &&
                    activeEditor.document.uri.toString() === document.uri.toString() &&
                    selection.contains(position)
                ) {
                    try {
                        const raw = await client.sendRequest<LspHover | null>("telos/hoverRange", {
                            textDocument: { uri: document.uri.toString() },
                            range: {
                                start: { line: selection.start.line, character: selection.start.character },
                                end: { line: selection.end.line, character: selection.end.character }
                            }
                        }, token)
                        if (raw) {
                            return client.protocol2CodeConverter.asHover(raw)
                        }
                    } catch {
                        // Fall back cleanly to standard hover when server lacks telos/hoverRange
                    }
                }
                return next(document, position, token)
            },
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

    client = new LanguageClient("telosLsp", "Telos Language Server", serverOptions, clientOptions)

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
            onStarted: () => refreshVirtualTelosDocuments(),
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

    context.subscriptions.push(
        languages.setLanguageConfiguration("telos", {
            onEnterRules: buildOnEnterRules()
        })
    )

    void ensureWatcherExcludes()

    virtualSourceChanged = new EventEmitter<Uri>()
    context.subscriptions.push(virtualSourceChanged)

    const virtualSourceProvider: TextDocumentContentProvider = {
        onDidChange: virtualSourceChanged.event,
        provideTextDocumentContent: async (uri: Uri): Promise<string> => {
            try {
                await ensureLspClientLifecycle(context).startIfEnabled()
            } catch (error) {
                lspOutput?.appendLine(`Language server startup failed before virtual source request: ${String(error)}`)
                return ""
            }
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

    const ensureVirtualTelosLanguage = (doc: TextDocument) => {
        if (doc.uri.scheme === "telos" && doc.languageId !== "telos") {
            void languages.setTextDocumentLanguage(doc, "telos")
        }
    }
    for (const doc of workspace.textDocuments) {
        ensureVirtualTelosLanguage(doc)
    }
    context.subscriptions.push(workspace.onDidOpenTextDocument(ensureVirtualTelosLanguage))

    statusBarController = new AnalysisStatusBarController()
    context.subscriptions.push(statusBarController)

    ensureLspClientLifecycle(context)

    context.subscriptions.push(commands.registerCommand("telos.restartLanguageServer", async () => {
        await restartLspClient(context)
        refreshVirtualTelosDocuments()
    }))
    context.subscriptions.push(commands.registerCommand("telos.showLanguageServerOutput", () => lspOutput?.show()))
    context.subscriptions.push(commands.registerCommand("telos.showAnalysisStatus", async () => {
        await statusBarController?.showStatusPopover()
    }))
    context.subscriptions.push(commands.registerCommand("telos.toggleParameterHints", async () => {
        const config = workspace.getConfiguration("telos")
        const current = config.get<string>("inlayHints.parameterNames", "literals")
        const next = current === "off" ? "literals" : "off"
        await config.update("inlayHints.parameterNames", next, ConfigurationTarget.Global)
    }))
    context.subscriptions.push(commands.registerCommand("telos.toggleRouteArmHints", async () => {
        const config = workspace.getConfiguration("telos")
        const current = config.get<boolean>("inlayHints.routeArm", false)
        await config.update("inlayHints.routeArm", !current, ConfigurationTarget.Global)
    }))
    context.subscriptions.push(commands.registerCommand("telos.toggleXRayMode", async () => {
        const config = workspace.getConfiguration("telos")
        const current = config.get<boolean>("inlayHints.chainingHints", false)
        await config.update("inlayHints.chainingHints", !current, ConfigurationTarget.Global)
    }))
    context.subscriptions.push(commands.registerCommand("telos.showServerStats", async () => {
        if (!lspClient) {
            void window.showInformationMessage("Telos Language Server is not running.")
            return
        }
        try {
            const stats = await lspClient.sendRequest<unknown>("telos/serverStats", {})
            lspOutput?.appendLine(`[stats] ${JSON.stringify(stats, null, 2)}`)
            lspOutput?.show(true)
        } catch (error) {
            const message = `Telos server stats are not available yet: ${String(error)}`
            lspOutput?.appendLine(message)
            void window.showInformationMessage("Telos server stats are not supported by the running server.")
        }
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
