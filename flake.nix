{
  # Only what `packages.default` and `packages.full` build from. The dev
  # shell's inputs sit in nix/dev/flake.nix, so a flake that takes mmz as an
  # input locks these and nothing else.
  inputs = {
    flake-parts = {
      url = "github:hercules-ci/flake-parts";
      inputs.nixpkgs-lib.follows = "nixpkgs";
    };
    naersk = {
      url = "github:nix-community/naersk";
      inputs.nixpkgs.follows = "nixpkgs";
      # naersk's own toolchain option, unused here: the build takes nixpkgs'
      # rustc and cargo.
      inputs.fenix.follows = "";
    };
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
  };

  outputs =
    inputs@{ flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      imports = [ flake-parts.flakeModules.partitions ];

      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-darwin"
        "x86_64-linux"
      ];

      # `nix develop` loads the dev partition, and with it nix/dev's inputs;
      # `nix build` and `nix run` never do.
      partitionedAttrs.devShells = "dev";
      partitions.dev = {
        extraInputsFlake = ./nix/dev;
        module = ./nix/dev/shell.nix;
      };

      perSystem =
        { lib, pkgs, ... }:
        let
          naersk' = pkgs.callPackage inputs.naersk { };
          # The Cargo build reads the manifests, the crate sources and the
          # JSON Schemas `include_str!` embeds. Tests, docs, the site, tasks
          # and examples are not build inputs.
          src = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [
              ./Cargo.lock
              ./Cargo.toml
              ./schema
              ./src
            ];
          };
        in
        {
          # For `nix build` & `nix run`. The same two flavours the release
          # publishes: `default` carries the Rust grammar alone, `full` carries
          # every one. Nix is the cheap place to offer the choice — no CI matrix
          # leg, and an overlay can override `cargoBuildOptions` for any subset in
          # between, which is the freedom a prebuilt asset cannot give.
          packages.default = naersk'.buildPackage {
            inherit src;
          };

          packages.full = naersk'.buildPackage {
            inherit src;
            cargoBuildOptions =
              prev:
              prev
              ++ [
                "--features"
                "lang-all"
              ];
          };
        };
    };
}
