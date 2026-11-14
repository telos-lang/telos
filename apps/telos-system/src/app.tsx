import { useCallback, useEffect, useRef, useState, type FormEvent } from "react";
import { useNavigate, useSearch } from "@tanstack/react-router";
import {
  artifactProductIdentityKeySchema,
  declarationIdentityKeySchema,
  environmentIdSchema,
  memberIdentityKeySchema,
  packageIdentityKeySchema,
  systemApi,
  type BrowserMember,
  type BrowserSnapshot,
  type CallableSelector,
  type CellResult,
  type CellResponse,
  type EnvironmentCatalog,
  type EnvironmentId,
  type NominalBrowserDeclaration,
  type PublishedTypeFact,
  type QueryResponse,
  type RuntimeSnapshot,
  type RuntimeValue,
  type SystemQuery,
  type SystemSession,
} from "./lib/system-api";
import { RelationGraph } from "./components/relation-graph";

type Area = "environment" | "browser" | "queries" | "workspace";
type ConnectionState = "checking" | "connected" | "disconnected";
type BrowserRelationKind = BrowserSnapshot["relations"][number]["kind"];
type QueryKind = "declarationLookup" | "memberLookup" | "relationCheck" | "conformanceCheck" | "productInspection";

type QueryRun = {
  id: number;
  query: SystemQuery;
  status: "pending" | "complete" | "error";
  response?: QueryResponse;
  error?: string;
};

type CellRun = {
  id: number;
  requestId: string;
  source: string;
  status: "pending" | "complete" | "error";
  response?: CellResponse;
  error?: string;
};

const areas: Array<{ id: Area; number: string; label: string; hint: string }> = [
  { id: "environment", number: "01", label: "Environment", hint: "Choose packages and start a session" },
  { id: "browser", number: "02", label: "Browser", hint: "Explore published package facts" },
  { id: "queries", number: "03", label: "Queries", hint: "Ask the active semantic snapshot" },
  { id: "workspace", number: "04", label: "Workspace", hint: "Run cells and inspect live values" },
];

const queryRelationKinds: BrowserRelationKind[] = [
  "classInheritance", "metaclassInheritance", "metaclassOf", "instanceOf", "properSubtype",
  "traitConformance", "traitRefinement", "traitRequirement", "traitImplementation", "memberOverride",
];

function asArea(value: unknown): Area {
  return value === "browser" || value === "queries" || value === "workspace" ? value : "environment";
}

function errorMessage(error: unknown): string {
  if (error instanceof Error && error.message.trim()) return error.message;
  return "The request could not be completed.";
}

function formatJson(value: unknown): string {
  const rendered = JSON.stringify(value, null, 2);
  return rendered ?? String(value);
}

function outcomeName(value: unknown): string {
  if (typeof value === "string") return value;
  if (typeof value === "object" && value !== null) {
    const record = value as Record<string, unknown>;
    for (const field of ["kind", "tag", "outcome"]) {
      if (typeof record[field] === "string") return record[field] as string;
    }
  }
  return "Response";
}

function displayDiagnostic(value: unknown): { message: string; severity: string } {
  if (typeof value === "string") return { message: value, severity: "Diagnostic" };
  if (typeof value === "object" && value !== null) {
    const record = value as Record<string, unknown>;
    return {
      message: typeof record.message === "string" ? record.message : formatJson(value),
      severity: typeof record.severity === "string" ? record.severity : "Diagnostic",
    };
  }
  return { message: String(value), severity: "Diagnostic" };
}

function labelRelationKind(kind: BrowserRelationKind): string {
  const labels: Record<BrowserRelationKind, string> = {
    contains: "Contains",
    classInheritance: "Class inheritance",
    metaclassInheritance: "Metaclass inheritance",
    metaclassOf: "Metaclass of",
    instanceOf: "Instance of",
    properSubtype: "Proper subtype",
    traitConformance: "Trait conformance",
    traitRefinement: "Trait refinement",
    traitRequirement: "Trait requirement",
    traitImplementation: "Trait implementation",
    memberOverride: "Member override",
  };
  return labels[kind];
}

function App() {
  const search = useSearch({ strict: false }) as { view?: string };
  const navigate = useNavigate();
  const activeArea = asArea(search.view);
  const [connection, setConnection] = useState<ConnectionState>("checking");
  const [catalog, setCatalog] = useState<EnvironmentCatalog | null>(null);
  const [hostError, setHostError] = useState("");
  const [selectedEnvironmentId, setSelectedEnvironmentId] = useState<EnvironmentId | "">("");
  const [selectedRootPackageKey, setSelectedRootPackageKey] = useState<string>("");
  const [session, setSession] = useState<SystemSession | null>(null);
  const [currentRuntimeVersion, setCurrentRuntimeVersion] = useState<SystemSession["runtimeVersion"] | null>(null);
  const [sessionBusy, setSessionBusy] = useState(false);
  const [sessionError, setSessionError] = useState("");
  const [browser, setBrowser] = useState<BrowserSnapshot | null>(null);
  const [browserLoading, setBrowserLoading] = useState(false);
  const [browserError, setBrowserError] = useState("");
  const [runtime, setRuntime] = useState<RuntimeSnapshot | null>(null);
  const [runtimeLoading, setRuntimeLoading] = useState(false);
  const [runtimeError, setRuntimeError] = useState("");
  const [selectedBrowserPackageKey, setSelectedBrowserPackageKey] = useState("");
  const [selectedModuleKey, setSelectedModuleKey] = useState("");
  const [selectedDeclarationKey, setSelectedDeclarationKey] = useState("");
  const [selectedMemberKey, setSelectedMemberKey] = useState("");
  const [queryKind, setQueryKind] = useState<QueryKind>("declarationLookup");
  const [queryDeclarationKey, setQueryDeclarationKey] = useState("");
  const [queryMemberKey, setQueryMemberKey] = useState("");
  const [queryRelationKind, setQueryRelationKind] = useState<Exclude<BrowserRelationKind, "contains">>("classInheritance");
  const [querySourceKey, setQuerySourceKey] = useState("");
  const [queryTargetKey, setQueryTargetKey] = useState("");
  const [queryTypeKey, setQueryTypeKey] = useState("");
  const [queryTraitKey, setQueryTraitKey] = useState("");
  const [queryProductPackageKey, setQueryProductPackageKey] = useState("");
  const [queryProductKey, setQueryProductKey] = useState("");
  const [queryHistory, setQueryHistory] = useState<QueryRun[]>([]);
  const [queryBusy, setQueryBusy] = useState(false);
  const queryId = useRef(0);
  const [cellSource, setCellSource] = useState("");
  const [pendingCellRequest, setPendingCellRequest] = useState<{ source: string; requestId: string } | null>(null);
  const [cellHistory, setCellHistory] = useState<CellRun[]>([]);
  const cellId = useRef(0);

  const environments = catalog?.environments ?? [];
  const selectedEnvironment = environments.find((environment) => environment.environmentId === selectedEnvironmentId);
  const declarationOptions: NominalBrowserDeclaration[] = (browser?.declarations ?? []).filter(
    (declaration): declaration is NominalBrowserDeclaration =>
      declaration.kind !== "function" && declaration.kind !== "constant",
  );
  const artifactProductsForPackage = (browser?.artifactProducts ?? []).filter(
    (product) => !queryProductPackageKey || product.packageIdentityKey === queryProductPackageKey,
  );
  const selectedPackage = browser?.packages.find((item) => item.identityKey === selectedBrowserPackageKey);
  const packageModules = browser?.modules.filter((module) => module.packageIdentityKey === selectedBrowserPackageKey) ?? [];
  const selectedModule = browser?.modules.find((module) => module.identityKey === selectedModuleKey);
  const moduleDeclarations = browser?.declarations.filter((declaration) => declaration.moduleIdentityKey === selectedModuleKey) ?? [];
  const selectedDeclaration = browser?.declarations.find((declaration) => declaration.identityKey === selectedDeclarationKey);
  const declarationMembers = browser?.members.filter((member) => member.ownerIdentityKey === selectedDeclarationKey) ?? [];
  const selectedMember = declarationMembers.find((member) => member.identityKey === selectedMemberKey);
  const declarationNameByIdentity = new Map((browser?.declarations ?? []).map((item) => [item.identityKey, item.name]));

  const loadEnvironments = useCallback(async () => {
    setConnection("checking");
    setHostError("");
    try {
      const result = await systemApi.getEnvironments();
      setCatalog(result);
      setConnection("connected");
      setSelectedEnvironmentId((current) =>
        result.environments.some((environment) => environment.environmentId === current)
          ? current
          : result.environments[0]?.environmentId ?? "",
      );
      setSelectedRootPackageKey("");
    } catch (error) {
      setCatalog(null);
      setConnection("disconnected");
      setHostError(errorMessage(error));
    }
  }, []);

  useEffect(() => {
    void loadEnvironments();
  }, [loadEnvironments]);

  useEffect(() => {
    if (!browser) {
      setSelectedBrowserPackageKey("");
      setSelectedModuleKey("");
      setSelectedDeclarationKey("");
      setSelectedMemberKey("");
      return;
    }
    setSelectedBrowserPackageKey((current) =>
      browser.packages.some((item) => item.identityKey === current) ? current : browser.packages[0]?.identityKey ?? "",
    );
    setSelectedModuleKey((current) =>
      browser.modules.some((item) => item.identityKey === current) ? current : browser.modules[0]?.identityKey ?? "",
    );
    setSelectedDeclarationKey((current) =>
      browser.declarations.some((item) => item.identityKey === current) ? current : "",
    );
    setSelectedMemberKey((current) =>
      browser.members.some((item) => item.identityKey === current) ? current : "",
    );
  }, [browser]);

  const chooseArea = (area: Area) => {
    void navigate({
      to: "/",
      search: (previous) => ({ ...previous, view: area }),
    });
  };

  const refreshBrowser = async (sessionId: SystemSession["sessionId"]) => {
    setBrowserLoading(true);
    setBrowserError("");
    try {
      setBrowser(await systemApi.getBrowser(sessionId));
    } catch (error) {
      setBrowserError(errorMessage(error));
    } finally {
      setBrowserLoading(false);
    }
  };

  const refreshRuntime = async (sessionId: SystemSession["sessionId"]) => {
    setRuntimeLoading(true);
    setRuntimeError("");
    try {
      const snapshot = await systemApi.getRuntime(sessionId);
      setRuntime(snapshot);
      setCurrentRuntimeVersion(snapshot.runtimeVersion);
    } catch (error) {
      setRuntimeError(errorMessage(error));
    } finally {
      setRuntimeLoading(false);
    }
  };

  const createSession = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!selectedEnvironmentId || !selectedRootPackageKey) return;
    setSessionBusy(true);
    setSessionError("");
    setBrowser(null);
    setRuntime(null);
    try {
      const created = await systemApi.createSession({
        environmentId: environmentIdSchema.parse(selectedEnvironmentId),
        rootPackageIdentityKey: packageIdentityKeySchema.parse(selectedRootPackageKey),
      });
      setSession(created);
      setCurrentRuntimeVersion(created.runtimeVersion);
      await Promise.all([refreshBrowser(created.sessionId), refreshRuntime(created.sessionId)]);
    } catch (error) {
      setSessionError(errorMessage(error));
    } finally {
      setSessionBusy(false);
    }
  };

  const closeSession = async () => {
    if (!session) return;
    setSessionBusy(true);
    setSessionError("");
    try {
      await systemApi.closeSession(session.sessionId);
      setSession(null);
      setCurrentRuntimeVersion(null);
      setBrowser(null);
      setRuntime(null);
      setBrowserError("");
      setRuntimeError("");
      setQueryHistory([]);
      setCellHistory([]);
      setPendingCellRequest(null);
    } catch (error) {
      setSessionError(errorMessage(error));
    } finally {
      setSessionBusy(false);
    }
  };

  const packageChoices = selectedEnvironment?.packages ?? [];
  const buildQuery = (): SystemQuery | null => {
    if (!browser) return null;
    const expectedSnapshotVersion = browser.snapshotVersion;
    switch (queryKind) {
      case "declarationLookup":
        return queryDeclarationKey
          ? { kind: "semantic", expectedSnapshotVersion, query: { kind: "declarationLookup", declarationIdentityKey: declarationIdentityKeySchema.parse(queryDeclarationKey) } }
          : null;
      case "memberLookup":
        return queryMemberKey
          ? { kind: "semantic", expectedSnapshotVersion, query: { kind: "memberLookup", memberIdentityKey: memberIdentityKeySchema.parse(queryMemberKey) } }
          : null;
      case "relationCheck":
        if (!querySourceKey || !queryTargetKey) return null;
        if (queryRelationKind === "memberOverride") {
          return {
            kind: "semantic",
            expectedSnapshotVersion,
            query: {
              kind: "relationCheck",
              relationKind: "memberOverride",
              sourceIdentityKey: memberIdentityKeySchema.parse(querySourceKey),
              targetIdentityKey: memberIdentityKeySchema.parse(queryTargetKey),
            },
          };
        }
        return {
          kind: "semantic",
          expectedSnapshotVersion,
          query: {
            kind: "relationCheck",
            relationKind: queryRelationKind,
            sourceIdentityKey: declarationIdentityKeySchema.parse(querySourceKey),
            targetIdentityKey: declarationIdentityKeySchema.parse(queryTargetKey),
          },
        };
      case "conformanceCheck":
        return queryTypeKey && queryTraitKey
          ? { kind: "semantic", expectedSnapshotVersion, query: { kind: "conformanceCheck", typeIdentityKey: declarationIdentityKeySchema.parse(queryTypeKey), traitIdentityKey: declarationIdentityKeySchema.parse(queryTraitKey) } }
          : null;
      case "productInspection":
        return queryProductPackageKey && queryProductKey.trim()
          ? {
              kind: "artifact",
              expectedSnapshotVersion,
              query: {
                kind: "productInspection",
                packageIdentityKey: packageIdentityKeySchema.parse(queryProductPackageKey),
                productIdentityKey: artifactProductIdentityKeySchema.parse(queryProductKey.trim()),
              },
            }
          : null;
    }
  };

  const submitQuery = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!session || !buildQuery()) return;
    const query = buildQuery();
    if (!query) return;
    const id = ++queryId.current;
    setQueryBusy(true);
    setQueryHistory((current) => [{ id, query, status: "pending" }, ...current]);
    try {
      const response = await systemApi.query(session.sessionId, query);
      setQueryHistory((current) => current.map((run) => (run.id === id ? { ...run, status: "complete", response } : run)));
    } catch (error) {
      setQueryHistory((current) => current.map((run) => (run.id === id ? { ...run, status: "error", error: errorMessage(error) } : run)));
    } finally {
      setQueryBusy(false);
    }
  };

  const submitCell = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!session || !cellSource.trim() || !currentRuntimeVersion) return;
    const id = ++cellId.current;
    const source = cellSource;
    const requestId =
      pendingCellRequest && pendingCellRequest.source === source
        ? pendingCellRequest.requestId
        : crypto.randomUUID();
    setPendingCellRequest({ source, requestId });
    setCellHistory((current) => [{ id, requestId, source, status: "pending" }, ...current]);
    try {
      const response = await systemApi.evaluateCell(session.sessionId, {
        requestId,
        expectedRuntimeVersion: currentRuntimeVersion,
        source,
      });
      setCurrentRuntimeVersion(response.runtimeVersion);
      setPendingCellRequest(null);
      setCellHistory((current) => current.map((run) => (run.id === id ? { ...run, status: "complete", response } : run)));
      void refreshRuntime(session.sessionId);
    } catch (error) {
      setCellHistory((current) => current.map((run) => (run.id === id ? { ...run, status: "error", error: errorMessage(error) } : run)));
    }
  };

  const hostStatusText = connection === "checking" ? "Checking host" : connection === "connected" ? "Host reachable" : "Host unavailable";
  const canCreateSession = connection === "connected" && !!selectedEnvironment && !!selectedRootPackageKey && !session && !sessionBusy;

  return (
    <div className="system-app">
      <header className="topbar">
        <a className="brand" href="/" aria-label="Telos System home" onClick={(event) => { event.preventDefault(); chooseArea("environment"); }}>
          <span className="brand-mark" aria-hidden="true"><span /><span /><span /></span>
          <span className="brand-copy"><strong>TELOS</strong><span>SYSTEM</span></span>
        </a>
        <div className="topbar-meta">
          <span className="topbar-caption">LOCAL SESSION WORKSPACE</span>
          <span className={`connection-pill connection-${connection}`}><span className="status-dot" />{hostStatusText}</span>
        </div>
      </header>

      <main className="page-shell">
        <div className="page-intro">
          <div>
            <p className="eyebrow">TELos runtime tools <span>·</span> System browser</p>
            <h1>Explore the system.</h1>
            <p className="intro-copy">Browse published package facts, run explicit code cells, and inspect a live session.</p>
          </div>
          {session ? (
            <div className="active-session-chip">
              <span className="status-dot" />
              <span><small>ACTIVE SESSION</small><code>{session.sessionId}</code></span>
            </div>
          ) : null}
        </div>

        <section className={`host-banner host-${connection}`} aria-label="System API status" aria-live="polite">
          <div className="host-icon" aria-hidden="true">{connection === "connected" ? "↗" : connection === "checking" ? "…" : "!"}</div>
          <div className="host-copy">
            <strong>{connection === "connected" ? "System API is responding" : connection === "checking" ? "Checking the local System API" : "Can’t reach the local System API"}</strong>
            <p>
              {connection === "connected"
                ? "Environment choices below are supplied by the host. Session features become available after you create one."
                : connection === "checking"
                  ? "Trying the configured same-origin endpoint."
                  : hostError || "Start a compatible Telos host, then retry to load validated environments."}
            </p>
            <code className="api-path">/_telos/system/v1/</code>
          </div>
          <button className="button button-secondary retry-button" type="button" onClick={() => void loadEnvironments()} disabled={connection === "checking"}>
            {connection === "checking" ? "Checking…" : "Retry connection"}
          </button>
        </section>

        <nav className="area-nav" aria-label="System areas">
          {areas.map((area) => (
            <button
              key={area.id}
              className={`area-link ${activeArea === area.id ? "area-link-active" : ""}`}
              type="button"
              aria-current={activeArea === area.id ? "page" : undefined}
              onClick={() => chooseArea(area.id)}
            >
              <span className="area-number">{area.number}</span>
              <span className="area-link-copy"><strong>{area.label}</strong><small>{area.hint}</small></span>
              <span className="area-chevron" aria-hidden="true">↗</span>
            </button>
          ))}
        </nav>

        {activeArea === "environment" ? (
          <section className="area-panel" aria-labelledby="environment-heading">
            <AreaHeading number="01" title="Environment" description="Choose a host-validated package set to open a persistent session." />
            {session ? (
              <div className="session-card">
                <div className="session-card-heading">
                  <div><p className="eyebrow">SESSION OPEN</p><h3>Ready to explore</h3></div>
                  <span className="session-status"><span className="status-dot" /> Live</span>
                </div>
                <div className="session-details">
                  <div><span className="field-label">Session identity</span><code>{session.sessionId}</code></div>
                  <div><span className="field-label">Environment</span><code>{session.environmentId}</code></div>
                  <div><span className="field-label">Root package identity</span><code>{session.rootPackageIdentityKey}</code></div>
                  <div><span className="field-label">Snapshot version</span><code>{session.snapshotVersion}</code></div>
                  <div><span className="field-label">Runtime version</span><code>{currentRuntimeVersion ?? session.runtimeVersion}</code></div>
                </div>
                {sessionError ? <InlineError message={sessionError} /> : null}
                <div className="session-card-footer"><span>Package browsing and live inspection are scoped to this session.</span><button className="button button-secondary" type="button" onClick={() => void closeSession()} disabled={sessionBusy}>{sessionBusy ? "Closing…" : "Close session"}</button></div>
              </div>
            ) : (
              <form className="environment-form" onSubmit={(event) => void createSession(event)}>
                {connection === "disconnected" ? (
                  <EmptyState title="Waiting for a host" body="Connect to the System API to load validated environments and package choices." />
                ) : connection === "checking" ? (
                  <EmptyState title="Loading environments" body="The app will show only environment and package choices returned by the host." busy />
                ) : environments.length === 0 ? (
                  <EmptyState title="No environments available" body="The host responded, but it did not publish any validated environments." />
                ) : (
                  <>
                    <div className="form-grid">
                      <label className="control-field" htmlFor="environment-select">
                        <span className="field-label">Validated environment</span>
                        <select id="environment-select" value={selectedEnvironmentId} onChange={(event) => { setSelectedEnvironmentId(environmentIdSchema.parse(event.target.value)); setSelectedRootPackageKey(""); }}>
                          {environments.map((environment) => <option key={environment.environmentId} value={environment.environmentId}>{environment.label}</option>)}
                        </select>
                      </label>
                      <div className="environment-summary">
                        <span className="field-label">Environment identity</span>
                        <code>{selectedEnvironment?.environmentId ?? "—"}</code>
                      </div>
                    </div>
                    <fieldset className="package-fieldset">
                      <legend><span className="field-label">Root package for this session</span><span className="selection-count">{selectedRootPackageKey ? "1 selected" : "0 selected"}</span></legend>
                      <p className="field-help">Select one root package offered by the host; its production closure will be resolved automatically.</p>
                      {packageChoices.length === 0 ? (
                        <p className="empty-inline">This environment has no package choices.</p>
                      ) : (
                        <div className="package-choice-list">
                          {packageChoices.map((choice) => (
                            <label className={`package-choice ${selectedRootPackageKey === choice.identityKey ? "package-choice-selected" : ""}`} key={choice.identityKey}>
                              <input type="radio" name="root-package" checked={selectedRootPackageKey === choice.identityKey} onChange={() => setSelectedRootPackageKey(choice.identityKey)} />
                              <span className="checkbox-visual" aria-hidden="true">●</span>
                              <span className="package-choice-name"><strong>{choice.name}</strong><small>{choice.version}</small></span>
                              <code>{choice.identityKey}</code>
                            </label>
                          ))}
                        </div>
                      )}
                    </fieldset>
                    {sessionError ? <InlineError message={sessionError} /> : null}
                    <div className="form-actions">
                      <p>{!selectedRootPackageKey ? "Choose a root package before creating a session." : "1 root package identity selected."}</p>
                      <button className="button button-primary" type="submit" disabled={!canCreateSession}>{sessionBusy ? "Creating session…" : "Create session"}<span aria-hidden="true">↗</span></button>
                    </div>
                  </>
                )}
              </form>
            )}
          </section>
        ) : null}

        {activeArea === "browser" ? (
          <section className="area-panel" aria-labelledby="browser-heading">
            <AreaHeading number="02" title="Browser" description="Navigate compiler and artifact facts published for the active session." />
            {!session ? (
              <EmptyState title="No active session" body="Create a session in Environment to browse package, module, declaration, and relation snapshots." />
            ) : browserLoading && !browser ? (
              <EmptyState title="Loading package snapshot" body="Reading the host-published browser snapshot for this session." busy />
            ) : browserError && !browser ? (
              <EmptyState title="Browser snapshot unavailable" body={browserError} action={<button className="button button-secondary" type="button" onClick={() => void refreshBrowser(session.sessionId)}>Retry snapshot</button>} />
            ) : browser ? (
              <>
                <div className="snapshot-bar"><span><span className="snapshot-led" /> Package snapshot</span><code>version {browser.snapshotVersion}</code><button className="text-button" type="button" onClick={() => void refreshBrowser(session.sessionId)} disabled={browserLoading}>{browserLoading ? "Refreshing…" : "Refresh"}</button></div>
                {browserError ? <InlineError message={browserError} /> : null}
                <div className="browser-columns">
                  <aside className="browser-sidebar" aria-label="Package and module navigation">
                    <div className="subsection-label">PACKAGES <span>{browser.packages.length}</span></div>
                    {browser.packages.length === 0 ? <p className="empty-inline">No packages in this snapshot.</p> : (
                      <div className="browser-package-list">
                        {browser.packages.map((item) => <button className={`browser-package ${item.identityKey === selectedBrowserPackageKey ? "browser-item-active" : ""}`} key={item.identityKey} type="button" onClick={() => { setSelectedBrowserPackageKey(item.identityKey); const firstModule = browser.modules.find((module) => module.packageIdentityKey === item.identityKey); setSelectedModuleKey(firstModule?.identityKey ?? ""); setSelectedDeclarationKey(""); }}><strong>{item.name}</strong><small>{item.version}</small></button>)}
                      </div>
                    )}
                    <div className="subsection-label module-label">MODULES <span>{packageModules.length}</span></div>
                    {packageModules.length === 0 ? <p className="empty-inline">No modules in this package snapshot.</p> : (
                      <div className="browser-module-list">
                        {packageModules.map((module) => <button className={`browser-module ${module.identityKey === selectedModuleKey ? "browser-item-active" : ""}`} key={module.identityKey} type="button" onClick={() => { setSelectedModuleKey(module.identityKey); setSelectedDeclarationKey(""); }}><span className="tree-branch" aria-hidden="true">↳</span><span>{module.path.length ? module.path.join(".") : "(root module)"}</span></button>)}
                      </div>
                    )}
                  </aside>
                  <div className="declaration-pane">
                    <div className="pane-heading"><div><span className="field-label">MODULE</span><h3>{selectedModule?.path.length ? selectedModule.path.join(".") : selectedModule ? "Root module" : "Select a module"}</h3></div><span className="count-badge">{moduleDeclarations.length} declarations</span></div>
                    {!selectedModule ? <p className="empty-inline">Choose a module from the package tree.</p> : moduleDeclarations.length === 0 ? <p className="empty-inline">No declarations were published for this module.</p> : (
                      <ul className="declaration-list">
                        {moduleDeclarations.map((declaration) => <li key={declaration.identityKey}><button className={`declaration-row ${declaration.identityKey === selectedDeclarationKey ? "declaration-row-active" : ""}`} type="button" onClick={() => { setSelectedDeclarationKey(declaration.identityKey); setSelectedMemberKey(""); }}><span className="declaration-glyph" aria-hidden="true">{declaration.kind.slice(0, 1).toUpperCase()}</span><span className="declaration-info"><strong>{declaration.name}</strong><small>{declaration.kind}</small></span><span className="row-arrow" aria-hidden="true">→</span></button></li>)}
                      </ul>
                    )}
                    {selectedDeclaration ? <div className="declaration-detail"><div className="detail-title"><span className="declaration-glyph" aria-hidden="true">{selectedDeclaration.kind.slice(0, 1).toUpperCase()}</span><div><span className="field-label">DECLARATION</span><h4>{selectedDeclaration.name}</h4></div></div><dl><div><dt>Kind</dt><dd>{selectedDeclaration.kind}</dd></div><div><dt>Identity key</dt><dd><code>{selectedDeclaration.identityKey}</code></dd></div><div><dt>Package identity</dt><dd><code>{selectedDeclaration.packageIdentityKey}</code></dd></div></dl></div> : null}
                    {selectedDeclaration ? (
                      <section className="member-browser" aria-labelledby="members-heading">
                        <div className="pane-heading"><div><span className="field-label">DECLARATION MEMBERS</span><h3 id="members-heading">Members and signatures</h3></div><span className="count-badge">{declarationMembers.length}</span></div>
                        {declarationMembers.length === 0 ? <p className="empty-inline">No member identities were published for this declaration.</p> : (
                          <div className="member-browser-grid">
                            <ul className="member-list" aria-label={`Members of ${selectedDeclaration.name}`}>
                              {declarationMembers.map((member) => (
                                <li key={member.identityKey}>
                                  <button className={`member-row ${member.identityKey === selectedMemberKey ? "member-row-active" : ""}`} type="button" onClick={() => setSelectedMemberKey(member.identityKey)}>
                                    <span className="member-row-title"><strong>{member.name}</strong><small>{member.kind}{member.signature ? ` · ${member.signature.side.toLowerCase()}` : ""}</small></span>
                                    <code>{member.identityKey}</code>
                                  </button>
                                </li>
                              ))}
                            </ul>
                            {selectedMember ? <MemberDetail member={selectedMember} ownerName={selectedDeclaration.name} /> : <EmptyState title="Select a member" body="Member identity and published signature details appear here." />}
                          </div>
                        )}
                      </section>
                    ) : null}
                  </div>
                </div>
                <RelationGraph snapshot={browser} />
              </>
            ) : <EmptyState title="No browser snapshot" body="The host has not returned package browser data for this session." />}
          </section>
        ) : null}

        {activeArea === "queries" ? (
          <section className="area-panel" aria-labelledby="queries-heading">
            <AreaHeading number="03" title="Queries" description="Run a typed query against the active package snapshot and keep every outcome in view." />
            {!session ? <EmptyState title="No active session" body="Create a session in Environment before querying semantic or artifact products." /> : !browser ? <EmptyState title={browserError ? "Package snapshot unavailable" : "Waiting for package snapshot"} body={browserError || "Queries use the identities and products published in the active session’s browser snapshot."} busy={browserLoading} action={browserError ? <button className="button button-secondary" type="button" onClick={() => void refreshBrowser(session.sessionId)}>Retry snapshot</button> : undefined} /> : (
              <>
                <div className="query-context"><span className="context-icon" aria-hidden="true">⌕</span><p>Queries read this session’s published products. Outcomes such as <code>unknown</code>, <code>unavailable</code>, or <code>blocked</code> are retained as returned.</p><code>snapshot {browser.snapshotVersion}</code></div>
                <form className="query-form" onSubmit={(event) => void submitQuery(event)}>
                  <div className="query-form-top"><div><span className="field-label">NEW QUERY</span><h3>Choose an operation</h3></div><label className="query-type-select" htmlFor="query-kind"><span className="sr-only">Query operation</span><select id="query-kind" value={queryKind} onChange={(event) => setQueryKind(event.target.value as QueryKind)}><option value="declarationLookup">Declaration lookup</option><option value="memberLookup">Member lookup</option><option value="relationCheck">Relation check</option><option value="conformanceCheck">Trait conformance</option><option value="productInspection">Artifact product inspection</option></select></label></div>
                  <div className="query-fields">
                    {queryKind === "declarationLookup" ? <IdentitySelect id="query-declaration" label="Declaration identity" value={queryDeclarationKey} onChange={setQueryDeclarationKey} declarations={declarationOptions} /> : null}
                    {queryKind === "memberLookup" ? <MemberIdentitySelect id="query-member" label="Published member identity" value={queryMemberKey} onChange={setQueryMemberKey} members={browser.members} owners={declarationNameByIdentity} /> : null}
                    {queryKind === "relationCheck" ? <><label className="control-field" htmlFor="query-relation-kind"><span className="field-label">Relation kind</span><select id="query-relation-kind" value={queryRelationKind} onChange={(event) => { setQueryRelationKind(event.target.value as typeof queryRelationKind); setQuerySourceKey(""); setQueryTargetKey(""); }}>{queryRelationKinds.map((kind) => <option value={kind} key={kind}>{labelRelationKind(kind)}</option>)}</select></label>{queryRelationKind === "memberOverride" ? <><MemberIdentitySelect id="query-source" label="Overriding member" value={querySourceKey} onChange={setQuerySourceKey} members={browser.members} owners={declarationNameByIdentity} /><MemberIdentitySelect id="query-target" label="Overridden member" value={queryTargetKey} onChange={setQueryTargetKey} members={browser.members} owners={declarationNameByIdentity} /></> : <><IdentitySelect id="query-source" label="Source declaration" value={querySourceKey} onChange={setQuerySourceKey} declarations={declarationOptions} /><IdentitySelect id="query-target" label="Target declaration" value={queryTargetKey} onChange={setQueryTargetKey} declarations={declarationOptions} /></>}</> : null}
                    {queryKind === "conformanceCheck" ? <><IdentitySelect id="query-type" label="Type declaration" value={queryTypeKey} onChange={setQueryTypeKey} declarations={declarationOptions} /><IdentitySelect id="query-trait" label="Trait declaration" value={queryTraitKey} onChange={setQueryTraitKey} declarations={declarationOptions} /></> : null}
                    {queryKind === "productInspection" ? <><label className="control-field" htmlFor="query-product-package"><span className="field-label">Package identity</span><select id="query-product-package" value={queryProductPackageKey} onChange={(event) => { setQueryProductPackageKey(event.target.value); setQueryProductKey(""); }}><option value="">Select a package</option>{browser.packages.map((item) => <option key={item.identityKey} value={item.identityKey}>{item.name} · {item.version}</option>)}</select></label><label className="control-field" htmlFor="query-product"><span className="field-label">Published artifact product</span><select id="query-product" value={queryProductKey} onChange={(event) => setQueryProductKey(event.target.value)}><option value="">Select a product</option>{artifactProductsForPackage.map((product) => <option key={product.identityKey} value={product.identityKey}>{product.label} ({product.kind})</option>)}</select></label></> : null}
                  </div>
                  <div className="query-submit-row"><p>Results are tied to the snapshot version returned by the host.</p><button className="button button-primary" type="submit" disabled={!buildQuery() || queryBusy}>{queryBusy ? "Querying…" : "Run query"}<span aria-hidden="true">↗</span></button></div>
                </form>
                <section className="history-section" aria-labelledby="query-history-heading"><div className="history-heading"><div><span className="field-label">SESSION HISTORY</span><h3 id="query-history-heading">Query outcomes</h3></div><span className="count-badge">{queryHistory.length}</span></div>
                    {queryHistory.length === 0 ? <p className="empty-inline history-empty">Query responses will appear here and remain visible for this session.</p> : <ol className="query-history">{queryHistory.map((run) => <li className="query-history-card" key={run.id}><div className="history-card-heading"><div><span className="history-index">Q{String(run.id).padStart(2, "0")}</span><strong>{run.query.query.kind}</strong></div><span className={`outcome-pill outcome-${run.status}`}>{run.status === "pending" ? "In progress" : run.status === "error" ? "Request error" : outcomeName(run.response?.outcome)}</span></div><QuerySummary query={run.query} /><div className="history-result">{run.error ? <InlineError message={run.error} /> : run.response ? <><div className="snapshot-result"><span>Snapshot version</span><code>{run.response.snapshotVersion}</code></div><div className="query-outcome-detail"><span className={`outcome-pill outcome-tag-${run.response.outcome}`}>{run.response.outcome}</span>{run.response.outcome !== "known" && run.response.reason ? <p>{run.response.reason}</p> : null}<pre>{formatJson(run.response.outcome === "known" ? run.response.value : run.response)}</pre></div></> : <p>Waiting for the host response…</p>}</div></li>)}</ol>}
                </section>
              </>
            )}
          </section>
        ) : null}

        {activeArea === "workspace" ? (
          <section className="area-panel" aria-labelledby="workspace-heading">
            <AreaHeading number="04" title="Workspace" description="Evaluate a cell only when you submit it, then inspect read-only session snapshots." />
            {!session ? <EmptyState title="No active session" body="Create a session in Environment to evaluate cells and inspect live values." /> : (
              <div className="workspace-grid">
                <div className="workspace-main">
                  <form className="cell-editor" onSubmit={(event) => void submitCell(event)}>
                    <div className="workspace-session-bar"><span><small>SESSION</small><code>{session.sessionId}</code></span><button className="button button-secondary" type="button" onClick={() => void closeSession()} disabled={sessionBusy}>{sessionBusy ? "Closing…" : "Close session"}</button></div>
                    <div className="editor-heading"><div><span className="field-label">Telos cell</span><h3>Write and run code</h3></div><span className="explicit-badge"><span aria-hidden="true">●</span> Explicit execution</span></div>
                    <label className="sr-only" htmlFor="cell-source">Telos source code</label>
                    <textarea id="cell-source" value={cellSource} onChange={(event) => { setCellSource(event.target.value); setPendingCellRequest(null); }} spellCheck={false} placeholder="Enter Telos code to evaluate…" rows={9} />
                    <div className="editor-footer"><p>Typing and browsing never execute code. Submission runs this cell in the active session.</p><button className="button button-primary" type="submit" disabled={!cellSource.trim() || !currentRuntimeVersion || cellHistory.some((run) => run.status === "pending")}>Run cell<span aria-hidden="true">▶</span></button></div>
                  </form>
                  <section className="cell-history-section" aria-labelledby="cell-history-heading"><div className="history-heading"><div><span className="field-label">CELL HISTORY</span><h3 id="cell-history-heading">Evaluations</h3></div><span className="count-badge">{cellHistory.length}</span></div>
                    {cellHistory.length === 0 ? <p className="empty-inline history-empty">Submitted cells and their outcomes will appear here.</p> : <ol className="cell-history">{cellHistory.map((run) => <li className="cell-result-card" key={run.id}><div className="history-card-heading"><div><span className="history-index">C{String(run.id).padStart(2, "0")}</span><strong>Submitted cell</strong></div><span className={`outcome-pill outcome-${run.status}`}>{run.status === "pending" ? "Running" : run.status === "error" ? "Request error" : run.response?.outcome ?? "Complete"}</span></div><details className="cell-source-details"><summary>View submitted source</summary><pre>{run.source}</pre></details>{run.error ? <InlineError message={run.error} /> : run.response ? <div className="cell-response-layout"><section className="cell-response-result"><div className="result-heading"><span className="field-label">RESULT</span><code>runtime {run.response.runtimeVersion}</code></div>{"result" in run.response ? <pre>{formatCellResult(run.response.result)}</pre> : <p className="muted-copy">No successful result value was returned.</p>}</section><section className="cell-diagnostics"><div className="result-heading"><span className="field-label">DIAGNOSTICS</span><span className="count-badge">{run.response.diagnostics.length}</span></div>{run.response.diagnostics.length === 0 ? <p className="muted-copy">No diagnostics returned.</p> : <ul>{run.response.diagnostics.map((diagnostic, index) => <li key={`${diagnostic.code}-${index}`}><span>{diagnostic.severity} · {diagnostic.code}</span><p>{diagnostic.message}</p>{diagnostic.range ? <code>Source range {diagnostic.range.start}–{diagnostic.range.end}</code> : null}</li>)}</ul>}</section></div> : <p className="muted-copy">Waiting for the host response…</p>}</li>)}</ol>}
                  </section>
                </div>
                <aside className="runtime-panel" aria-labelledby="runtime-heading">
                  <div className="runtime-heading"><div><span className="field-label">READ-ONLY SESSION VIEW</span><h3 id="runtime-heading">Live objects</h3></div><button className="icon-button" type="button" aria-label="Refresh live runtime snapshot" onClick={() => void refreshRuntime(session.sessionId)} disabled={runtimeLoading}>{runtimeLoading ? "…" : "↻"}</button></div>
                  <p className="runtime-note">Snapshot values only. Inspection does not invoke methods or getters.</p>
                  {runtimeError ? <InlineError message={runtimeError} /> : null}
                  {!runtime && runtimeLoading ? <EmptyState title="Reading runtime snapshot" body="Loading live classes and objects from this session." busy /> : !runtime ? <div className="runtime-empty"><p>No runtime snapshot is available yet.</p><button className="text-button" type="button" onClick={() => void refreshRuntime(session.sessionId)}>Load snapshot</button></div> : (
                    <>
                      <div className="runtime-version"><span>Runtime version</span><code>{runtime.runtimeVersion}</code></div>
                      {runtime.truncation.objectLimitReached || runtime.truncation.slotLimitReached || runtime.truncation.depthLimitReached || runtime.truncation.byteLimitReached ? (
                        <p className="runtime-note" role="status">
                          Snapshot truncated ({[
                            runtime.truncation.objectLimitReached ? "object limit" : "",
                            runtime.truncation.slotLimitReached ? "slot limit" : "",
                            runtime.truncation.depthLimitReached ? "depth limit" : "",
                            runtime.truncation.byteLimitReached ? "byte limit" : "",
                          ].filter(Boolean).join(", ")}).
                        </p>
                      ) : null}
                      <section className="runtime-section"><div className="subsection-label">LOADED CLASSES <span>{runtime.loadedClasses.length}</span></div>{runtime.loadedClasses.length === 0 ? <p className="empty-inline">No loaded classes were reported.</p> : <ul className="runtime-list">{runtime.loadedClasses.map((loadedClass) => <li key={loadedClass.runtimeIdentityKey}><span className="runtime-symbol class-symbol" aria-hidden="true">C</span><div><strong>{loadedClass.displayName}</strong><code>{loadedClass.runtimeIdentityKey}</code>{loadedClass.declarationIdentityKey ? <small>Declaration <code>{loadedClass.declarationIdentityKey}</code></small> : null}{loadedClass.metaclassRuntimeIdentityKey ? <small>Metaclass <code>{loadedClass.metaclassRuntimeIdentityKey}</code></small> : null}{loadedClass.superclassRuntimeIdentityKey ? <small>Superclass <code>{loadedClass.superclassRuntimeIdentityKey}</code></small> : null}</div></li>)}</ul>}</section>
                      <section className="runtime-section"><div className="subsection-label">LIVE OBJECTS <span>{runtime.objects.length}</span></div>{runtime.objects.length === 0 ? <p className="empty-inline">No live objects were reported.</p> : <ul className="runtime-list">{runtime.objects.map((object) => <li key={object.runtimeIdentityKey}><span className="runtime-symbol object-symbol" aria-hidden="true">O</span><div><strong>{object.displayName || "Object"}</strong><code>{object.runtimeIdentityKey}</code><small>Class <code>{object.classRuntimeIdentityKey}</code></small><details className="object-slots"><summary>Own data slots <span>{object.ownDataSlots.length}</span></summary>{object.ownDataSlots.length === 0 ? <p>No own data slots were reported.</p> : <ul>{object.ownDataSlots.map((slot, index) => <li key={`${slot.name}-${index}`}><span>{slot.name}</span><code>{formatSlotValue(slot.value)}</code></li>)}</ul>}</details></div></li>)}</ul>}</section>
                    </>
                  )}
                </aside>
              </div>
            )}
          </section>
        ) : null}

        <footer className="page-footer"><span>Telos System</span><span>Package facts and live session facts remain separate.</span><span>API <code>/_telos/system/v1/</code></span></footer>
      </main>
    </div>
  );
}

function AreaHeading({ number, title, description }: { number: string; title: string; description: string }) {
  return <div className="area-heading"><span>{number}</span><div><h2 id={`${title.toLowerCase()}-heading`}>{title}</h2><p>{description}</p></div></div>;
}

function EmptyState({ title, body, action, busy = false }: { title: string; body: string; action?: React.ReactNode; busy?: boolean }) {
  return <div className={`empty-state ${busy ? "empty-state-busy" : ""}`} role="status"><span className="empty-state-mark" aria-hidden="true">{busy ? "···" : "—"}</span><div><strong>{title}</strong><p>{body}</p>{action ? <div className="empty-state-action">{action}</div> : null}</div></div>;
}

function InlineError({ message }: { message: string }) {
  return <div className="inline-error" role="alert"><span aria-hidden="true">!</span><p>{message}</p></div>;
}

function IdentitySelect({ id, label, value, onChange, declarations }: { id: string; label: string; value: string; onChange: (value: string) => void; declarations: NominalBrowserDeclaration[] }) {
  return <label className="control-field" htmlFor={id}><span className="field-label">{label}</span><select id={id} value={value} onChange={(event) => onChange(event.target.value)}><option value="">Select a declaration</option>{declarations.map((declaration) => <option key={declaration.identityKey} value={declaration.identityKey}>{declaration.name} · {declaration.kind}</option>)}</select></label>;
}

function MemberIdentitySelect({ id, label, value, onChange, members, owners }: { id: string; label: string; value: string; onChange: (value: string) => void; members: BrowserMember[]; owners: Map<string, string> }) {
  return <label className="control-field" htmlFor={id}><span className="field-label">{label}</span><select id={id} value={value} onChange={(event) => onChange(event.target.value)}><option value="">Select a member</option>{members.map((member) => <option key={member.identityKey} value={member.identityKey}>{owners.get(member.ownerIdentityKey) ?? member.ownerIdentityKey} · {member.name} · {member.kind}{member.signature ? ` · ${member.signature.side.toLowerCase()}` : ""}</option>)}</select></label>;
}

function MemberDetail({ member, ownerName }: { member: BrowserMember; ownerName: string }) {
  const signature = member.signature;
  return <article className="member-detail" aria-labelledby="member-detail-heading">
    <div className="detail-title"><span className="declaration-glyph" aria-hidden="true">M</span><div><span className="field-label">PUBLISHED MEMBER</span><h4 id="member-detail-heading">{member.name}</h4></div></div>
    <dl><div><dt>Kind</dt><dd>{member.kind}</dd></div><div><dt>Owner</dt><dd>{ownerName}</dd></div><div><dt>Identity key</dt><dd><code>{member.identityKey}</code></dd></div>{member.parentIdentityKey ? <div><dt>Parent member</dt><dd><code>{member.parentIdentityKey}</code></dd></div> : null}</dl>
    {!signature ? <p className="empty-inline">No signature facts were published for this member.</p> : signature.kind === "field" ? <section className="signature-card"><div className="signature-heading"><strong>Field signature</strong><span>{signature.side.toLowerCase()} side · {signature.mutable ? "mutable" : "immutable"}</span></div><SignatureFact label="Declared type" fact={signature.declaredType} /></section> : <section className="signature-card"><div className="signature-heading"><strong>Callable signature</strong><span>{signature.side.toLowerCase()} side · {formatSelector(signature.selector)}</span></div><div className="signature-list"><span className="field-label">PARAMETERS</span>{signature.parameters.length === 0 ? <p className="empty-inline">No parameters.</p> : <ol>{signature.parameters.map((parameter) => <li key={parameter.ordinal}><strong>{parameter.externalLabel ? `${parameter.externalLabel}: ` : ""}{parameter.localName}</strong><span>{parameter.rest === "None" ? "fixed" : `${parameter.rest.toLowerCase()} rest`} · {formatJson(parameter.contract)}</span><SignatureFact label="Declared type" fact={parameter.declaredType} />{parameter.contractType ? <SignatureFact label="Contract type" fact={parameter.contractType} /> : null}</li>)}</ol>}</div><SignatureFact label="Declared return" fact={signature.declaredReturn} />{signature.inferredReturn ? <SignatureFact label="Inferred return" fact={signature.inferredReturn} /> : null}<p className="signature-validation"><span>Return validation</span><code>{formatJson(signature.returnValidation)}</code></p></section>}
  </article>;
}

function formatSelector(selector: CallableSelector): string {
  const base = selector.base.kind === "named" ? selector.base.name : "[]";
  const slots = selector.slots.map((slot) => slot.kind === "label" ? slot.name : "_").join(", ");
  return `${base}${slots ? `(${slots})` : ""} · ${selector.kind.toLowerCase()}`;
}

function SignatureFact({ label, fact }: { label: string; fact: PublishedTypeFact }) {
  const evidence = fact.evidence ? fact.evidence.kind === "declared" ? `Declared · ${fact.evidence.basis}` : `Inferred · ${fact.evidence.status ?? "status unavailable"} · ${fact.evidence.origin ?? "origin unavailable"}` : "";
  const value = fact.kind === "known" ? fact.displayText : `${fact.kind === "unknown" ? "Unknown" : "Dynamic"} · ${formatJson(fact.reason)}`;
  return <div className="signature-fact"><span className="field-label">{label}</span><code>{value}</code>{evidence ? <small>{evidence}</small> : null}{fact.kind === "known" && fact.references.length ? <ul aria-label={`${label} referenced declarations`}>{fact.references.map((reference) => <li key={reference.declarationIdentityKey}><span>{reference.displayLabel}</span><code>{reference.declarationIdentityKey}</code></li>)}</ul> : null}</div>;
}

function TextControl({ id, label, value, onChange, placeholder }: { id: string; label: string; value: string; onChange: (value: string) => void; placeholder: string }) {
  return <label className="control-field" htmlFor={id}><span className="field-label">{label}</span><input id={id} value={value} onChange={(event) => onChange(event.target.value)} placeholder={placeholder} /></label>;
}

function QuerySummary({ query }: { query: SystemQuery }) {
  return <details className="query-request-details"><summary>View query input</summary><pre>{formatJson(query)}</pre></details>;
}

function formatCellResult(result: CellResult): string {
  switch (result.kind) {
    case "unit":
      return "unit";
    case "value":
      return formatRuntimeValue(result.value);
  }
}

function formatRuntimeValue(value: RuntimeValue): string {
  switch (value.kind) {
    case "scalar":
      switch (value.scalar.type) {
        case "nil":
          return "nil";
        case "bool":
          return String(value.scalar.value);
        case "int":
          return value.scalar.value;
        case "float":
          return String(value.scalar.value);
        case "string":
          return `${JSON.stringify(value.scalar.value)}${value.scalar.truncated ? " (truncated)" : ""}`;
        case "symbol":
          return `#${value.scalar.value}`;
      }
    case "reference":
      return `Reference ${value.displayName ? `${value.displayName} · ` : ""}${value.runtimeIdentityKey} (class ${value.classRuntimeIdentityKey})`;
    case "truncated":
      return `Value truncated (${value.reason})`;
  }
}

function formatSlotValue(value: RuntimeSnapshot["objects"][number]["ownDataSlots"][number]["value"]): string {
  return formatRuntimeValue(value);
}

export default App;
