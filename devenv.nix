{pkgs, ...}: {
  imports = [./devenv.kind.nix];

  languages.rust = {
    enable = true;
    # rustup reads the same file outside Nix.
    toolchainFile = ./rust-toolchain.toml;
  };

  packages = [
    pkgs.shellcheck
    pkgs.typos
    pkgs.cargo-deny
    pkgs.cargo-nextest
    pkgs.bacon
    pkgs.git-cliff # CHANGELOG.md, scripts/release.sh
    pkgs.cargo-edit # cargo set-version, scripts/release.sh
  ];

  # Secrets and local overrides come from the gitignored .env file. See .env.example.
  dotenv.enable = true;

  # scripts/check.sh is the single gate; `check fast` is its cheap tier.
  scripts.check.exec = ''
    exec "$DEVENV_ROOT/scripts/check.sh" "$@"
  '';

  enterShell = ''
    echo "chadcn: run 'check'"
  '';

  # rustfmt and clippy are not hooks on purpose: `check` covers them and commits stay fast.
  git-hooks.hooks = {
    convco.enable = true;
    ripsecrets.enable = true;
    typos.enable = true;
    shellcheck = {
      enable = true;
      excludes = ["^\\.envrc$"];
    };
  };
}
