import { invoke } from "@tauri-apps/api/core";
import type { ActionResult, EnvironmentReport } from "./types";

export function scanEnvironment(): Promise<EnvironmentReport> {
  return invoke("scan_environment");
}

export function installVersion(
  manager: string,
  language: string,
  version: string,
): Promise<ActionResult> {
  return invoke("install_version", { manager, language, version });
}

export function switchVersion(
  manager: string,
  language: string,
  version: string,
  projectDir?: string,
): Promise<ActionResult> {
  return invoke("switch_version", {
    manager,
    language,
    version,
    projectDir: projectDir || null,
  });
}

export function removeVersion(
  manager: string,
  language: string,
  version: string,
): Promise<ActionResult> {
  return invoke("remove_version", { manager, language, version });
}

export function removeGlobalPackage(
  ecosystem: string,
  name: string,
): Promise<ActionResult> {
  return invoke("remove_global_package", { ecosystem, name });
}
