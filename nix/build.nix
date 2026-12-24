# Builds conceptory from this repository with `pkgs`, which must have rust-overlay applied. The
# overlay and the flake's checks both call this, so they share the same derivations.
{
  pkgs,
  crane,
  # Revision and date of the commit, which the CLI shows with --version.
  buildInfo ? null,
}:
let
  inherit (pkgs) lib;
  root = ../.;
  version = (lib.importTOML (root + "/Cargo.toml")).workspace.package.version;

  # Use the same toolchain for the devShell and the package builds.
  rustToolchain = pkgs.rust-bin.fromRustupToolchainFile (root + "/rust-toolchain.toml");
  craneLib = (crane.mkLib pkgs).overrideToolchain (_: rustToolchain);
  # conceptory_okf embeds guides/ with rust-embed. The clippy check reads clippy.toml.
  commonArgs = {
    src = lib.fileset.toSource {
      inherit root;
      fileset = lib.fileset.unions [
        (root + "/Cargo.toml")
        (root + "/Cargo.lock")
        (root + "/clippy.toml")
        (root + "/crates")
        (root + "/guides")
      ];
    };
    pname = "conceptory";
    inherit version;
    strictDeps = true;
  };
  # Build only the dependencies first, once for each profile. The package builds in release, which
  # needs neither the metadata of `cargo check` nor the dev-dependencies.
  cargoArtifacts = craneLib.buildDepsOnly (
    commonArgs
    // {
      buildPhaseCargoCommand = "cargoWithProfile build --locked";
      doCheck = false;
    }
  );
  # The clippy and test checks build in the dev profile, which compiles much faster than release.
  # The empty profile runs cargo without --profile, as `cargo clippy` and `cargo test` run locally.
  devArgs = commonArgs // {
    CARGO_PROFILE = "";
  };
  devCargoArtifacts = craneLib.buildDepsOnly (devArgs // { pname = "conceptory-dev"; });

  # The viewer SPA embedded in the conceptory CLI.
  viewer = pkgs.stdenv.mkDerivation (finalAttrs: {
    pname = "conceptory-viewer";
    inherit version;
    src = lib.fileset.toSource {
      inherit root;
      fileset = lib.fileset.unions [
        (root + "/package.json")
        (root + "/pnpm-lock.yaml")
        (root + "/pnpm-workspace.yaml")
        (root + "/vite.config.ts")
        (root + "/packages/conceptory/package.json")
        (root + "/packages/conceptory/tsconfig")
        (root + "/packages/conceptory/src")
        (root + "/viewer/package.json")
        (root + "/viewer/index.html")
        (root + "/viewer/tsconfig.json")
        (root + "/viewer/tsconfig.app.json")
        (root + "/viewer/tsconfig.node.json")
        (root + "/viewer/vite.config.ts")
        (root + "/viewer/src")
      ];
    };
    pnpmDeps = pkgs.fetchPnpmDeps {
      inherit (finalAttrs) pname version src;
      inherit (pkgs) pnpm;
      fetcherVersion = 4;
      # pnpm leaves an empty v11/links in the store on darwin but not on Linux, which changes the hash.
      # Offline installs only need v11/files and the index.
      preFixup = ''
        rm -rf "$storePath/v11/links"
      '';
      hash = "sha256-PoEOGI8NzviTr5YnAEyE8SlJ68r//w/W6BYTmuPthxU=";
    };
    nativeBuildInputs = [
      pkgs.nodejs_26
      pkgs.pnpm
      pkgs.pnpmConfigHook
    ]
    # Point the native binaries distributed via npm at Nix's dynamic linker and libraries.
    ++ lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.autoPatchelfHook ];
    buildInputs = lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.stdenv.cc.cc.lib ];
    buildPhase = ''
      runHook preBuild
      cd viewer
      ../node_modules/.bin/vp build
      runHook postBuild
    '';
    installPhase = ''
      runHook preInstall
      cp -r dist $out
      runHook postInstall
    '';
  });
in
{
  inherit
    rustToolchain
    craneLib
    commonArgs
    cargoArtifacts
    devArgs
    devCargoArtifacts
    viewer
    ;

  conceptory = craneLib.buildPackage (
    commonArgs
    // {
      inherit cargoArtifacts;
      cargoExtraArgs = "--locked --package conceptory";
      # Tests run in the flake's checks.
      doCheck = false;
      env = {
        CONCEPTORY_VIEWER_DIST = viewer;
      }
      // lib.optionalAttrs (buildInfo != null) { CONCEPTORY_BUILD = buildInfo; };
      meta.mainProgram = "conceptory";
    }
  );

  # ast-grep rules distributed to downstream repositories, with one directory per language. Each
  # repository links to this package and points sgconfig.yaml at the directories for the languages
  # it uses.
  ast-grep-rules = pkgs.runCommand "conceptory-ast-grep-rules" { } ''
    cp -r ${
      lib.fileset.toSource {
        root = root + "/ast-grep/rules";
        fileset = root + "/ast-grep/rules";
      }
    } $out
  '';
}
