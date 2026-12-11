import { useCallback, useEffect, useState } from "react";
import "./App.css";
import {
  installVersion,
  removeGlobalPackage,
  removeVersion,
  scanEnvironment,
  switchVersion,
} from "./api";
import {
  EnvironmentReport,
  GlobalPackageGroup,
  LANGUAGE_LABELS,
  MANAGER_LABELS,
  RuntimeInfo,
  SUPPORTS_LOCAL_SCOPE,
} from "./types";

interface LogEntry {
  id: number;
  text: string;
  ok: boolean;
}

let logIdSeq = 0;

function RuntimeCard({
  runtime,
  busy,
  projectDir,
  onInstall,
  onSwitch,
  onSwitchLocal,
  onRemove,
}: {
  runtime: RuntimeInfo;
  busy: boolean;
  projectDir: string;
  onInstall: (version: string) => void;
  onSwitch: (version: string) => void;
  onSwitchLocal: (version: string) => void;
  onRemove: (version: string) => void;
}) {
  const [newVersion, setNewVersion] = useState("");
  const label = LANGUAGE_LABELS[runtime.language] ?? runtime.language;
  const managerLabel = MANAGER_LABELS[runtime.manager] ?? runtime.manager;
  const canScopeToProject =
    projectDir.trim() !== "" && SUPPORTS_LOCAL_SCOPE.has(runtime.manager);

  return (
    <div className={`card ${runtime.unmanaged ? "card-unmanaged" : ""}`}>
      <div className="card-header">
        <h3>{label}</h3>
        <span className={`badge ${runtime.unmanaged ? "badge-warn" : "badge-ok"}`}>
          {managerLabel}
        </span>
      </div>

      {runtime.unmanaged && (
        <p className="hint">
          Instalação única no sistema, fora de qualquer gerenciador de versões.
        </p>
      )}

      <ul className="version-list">
        {runtime.versions.map((v) => (
          <li key={v.version} className={v.active ? "version-active" : ""}>
            <span className="version-dot" aria-hidden>
              {v.active ? "●" : "○"}
            </span>
            <span className="version-text">{v.version}</span>
            {v.scope && <span className="scope">{v.scope}</span>}
            {!runtime.unmanaged && (
              <span className="version-actions">
                {!v.active && (
                  <button
                    disabled={busy}
                    onClick={() => onSwitch(v.version)}
                    title="Tornar a versão padrão (global)"
                  >
                    usar
                  </button>
                )}
                {canScopeToProject && (
                  <button
                    disabled={busy}
                    onClick={() => onSwitchLocal(v.version)}
                    title={`Usar esta versão só na pasta: ${projectDir}`}
                  >
                    usar só aqui
                  </button>
                )}
                <button
                  disabled={busy}
                  className="danger"
                  onClick={() => onRemove(v.version)}
                  title="Remover esta versão"
                >
                  remover
                </button>
              </span>
            )}
          </li>
        ))}
      </ul>

      {!runtime.unmanaged && (
        <form
          className="install-row"
          onSubmit={(e) => {
            e.preventDefault();
            if (newVersion.trim()) {
              onInstall(newVersion.trim());
              setNewVersion("");
            }
          }}
        >
          <input
            placeholder="ex: 20.11.0"
            value={newVersion}
            disabled={busy}
            onChange={(e) => setNewVersion(e.target.value)}
          />
          <button type="submit" disabled={busy || !newVersion.trim()}>
            instalar
          </button>
        </form>
      )}
    </div>
  );
}

function PackageGroupCard({
  group,
  busy,
  onRemove,
}: {
  group: GlobalPackageGroup;
  busy: boolean;
  onRemove: (name: string) => void;
}) {
  return (
    <div className="card">
      <div className="card-header">
        <h3>{group.ecosystem}</h3>
        <span className="badge badge-ok">{group.packages.length} pacotes</span>
      </div>
      {group.note && <p className="hint">{group.note}</p>}
      {group.packages.length === 0 ? (
        <p className="hint">Nenhum pacote global encontrado.</p>
      ) : (
        <ul className="package-list">
          {group.packages.map((p) => (
            <li key={p.name}>
              <span className="version-text">{p.name}</span>
              {p.version && <span className="scope">{p.version}</span>}
              <button
                disabled={busy}
                className="danger"
                onClick={() => onRemove(p.name)}
              >
                remover
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function App() {
  const [report, setReport] = useState<EnvironmentReport | null>(null);
  const [scanning, setScanning] = useState(true);
  const [busyKey, setBusyKey] = useState<string | null>(null);
  const [log, setLog] = useState<LogEntry[]>([]);
  const [projectDir, setProjectDir] = useState("");

  const pushLog = useCallback((text: string, ok: boolean) => {
    setLog((prev) => [{ id: logIdSeq++, text, ok }, ...prev].slice(0, 20));
  }, []);

  const refresh = useCallback(async () => {
    setScanning(true);
    try {
      const data = await scanEnvironment();
      setReport(data);
    } catch (err) {
      pushLog(`Falha ao escanear o ambiente: ${String(err)}`, false);
    } finally {
      setScanning(false);
    }
  }, [pushLog]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  async function runAction(
    key: string,
    action: () => Promise<{ success: boolean; output: string }>,
    successMsg: string,
  ) {
    setBusyKey(key);
    try {
      const result = await action();
      pushLog(
        result.success ? successMsg : `Falhou: ${result.output.slice(0, 300)}`,
        result.success,
      );
      await refresh();
    } catch (err) {
      pushLog(`Erro: ${String(err)}`, false);
    } finally {
      setBusyKey(null);
    }
  }

  const runtimes = report?.runtimes ?? [];
  const groups = report?.global_packages ?? [];

  return (
    <div className="app">
      <header className="topbar">
        <div>
          <h1>DevHub</h1>
          <p className="subtitle">Linguagens, frameworks e dependências — tudo num lugar só</p>
        </div>
        <button onClick={refresh} disabled={scanning}>
          {scanning ? "escaneando…" : "escanear novamente"}
        </button>
      </header>

      {report && report.available_managers.length > 0 && (
        <p className="managers-found">
          Gerenciadores detectados: {report.available_managers.join(", ")}
        </p>
      )}

      <section>
        <div className="section-header-row">
          <h2>Linguagens e versões</h2>
          <input
            className="project-dir-input"
            placeholder="Pasta de um projeto (opcional) — ex: C:\projetos\meu-app"
            value={projectDir}
            onChange={(e) => setProjectDir(e.target.value)}
          />
        </div>
        {projectDir.trim() !== "" && (
          <p className="hint">
            Com uma pasta preenchida, aparece a opção "usar só aqui" — fixa a
            versão só para esse projeto, sem mexer no padrão global.
          </p>
        )}
        {scanning && runtimes.length === 0 ? (
          <p className="hint">Escaneando o sistema…</p>
        ) : (
          <div className="grid">
            {runtimes.map((r) => {
              const key = `${r.manager}:${r.language}`;
              return (
                <RuntimeCard
                  key={key}
                  runtime={r}
                  busy={busyKey === key}
                  projectDir={projectDir}
                  onInstall={(version) =>
                    runAction(
                      key,
                      () => installVersion(r.manager, r.language, version),
                      `${version} instalado(a) para ${r.language}.`,
                    )
                  }
                  onSwitch={(version) =>
                    runAction(
                      key,
                      () => switchVersion(r.manager, r.language, version),
                      `${r.language} agora usa ${version} como padrão.`,
                    )
                  }
                  onSwitchLocal={(version) =>
                    runAction(
                      key,
                      () =>
                        switchVersion(r.manager, r.language, version, projectDir.trim()),
                      `${r.language} agora usa ${version} só em ${projectDir}.`,
                    )
                  }
                  onRemove={(version) => {
                    if (
                      window.confirm(
                        `Remover a versão ${version} de ${r.language} (${r.manager})?`,
                      )
                    ) {
                      runAction(
                        key,
                        () => removeVersion(r.manager, r.language, version),
                        `${version} removido(a) de ${r.language}.`,
                      );
                    }
                  }}
                />
              );
            })}
          </div>
        )}
      </section>

      <section>
        <h2>Pacotes globais</h2>
        <div className="grid">
          {groups.map((g) => (
            <PackageGroupCard
              key={g.ecosystem}
              group={g}
              busy={busyKey === `pkg:${g.ecosystem}`}
              onRemove={(name) => {
                if (window.confirm(`Remover ${name} (${g.ecosystem} global)?`)) {
                  runAction(
                    `pkg:${g.ecosystem}`,
                    () => removeGlobalPackage(g.ecosystem, name),
                    `${name} removido.`,
                  );
                }
              }}
            />
          ))}
        </div>
      </section>

      <section className="log-section">
        <h2>Histórico</h2>
        <ul className="log-list">
          {log.map((entry) => (
            <li key={entry.id} className={entry.ok ? "log-ok" : "log-err"}>
              {entry.text}
            </li>
          ))}
        </ul>
      </section>
    </div>
  );
}

export default App;
