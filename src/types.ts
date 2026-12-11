export interface VersionEntry {
  version: string;
  active: boolean;
  scope?: string | null;
}

export interface RuntimeInfo {
  language: string;
  manager: string;
  versions: VersionEntry[];
  unmanaged: boolean;
}

export interface GlobalPackage {
  name: string;
  version?: string | null;
}

export interface GlobalPackageGroup {
  ecosystem: string;
  note?: string | null;
  packages: GlobalPackage[];
}

export interface EnvironmentReport {
  runtimes: RuntimeInfo[];
  global_packages: GlobalPackageGroup[];
  available_managers: string[];
}

export interface ActionResult {
  success: boolean;
  output: string;
}

export const LANGUAGE_LABELS: Record<string, string> = {
  node: "Node.js",
  python: "Python",
  rust: "Rust",
  go: "Go",
  ruby: "Ruby",
  php: "PHP",
  java: "Java",
};

export const MANAGER_LABELS: Record<string, string> = {
  asdf: "asdf",
  nvm: "nvm",
  pyenv: "pyenv",
  rustup: "rustup",
  volta: "Volta",
  system: "sem gerenciador",
};
