# The dev shell. The root flake's `dev` partition loads this module with the
# inputs of nix/dev/flake.nix beside its own, so none of those inputs reach
# the lock of a flake that takes mmz as an input.
{ inputs, ... }:
{
  perSystem =
    { pkgs, system, ... }:
    {
      # For `nix develop`:
      devShells.default = pkgs.mkShell {
        # RUSTC_WRAPPER comes from the host session (global kache); the dev
        # shell inherits it and it never reaches the `nix build` sandbox.
        nativeBuildInputs = [
          inputs.cargo-crap-nix.packages.${system}.default
          inputs.ejectest.packages.${system}.default
          inputs.linecop.packages.${system}.default
          # `mt`: `just check-tasks` and the git hooks check tasks/ and each
          # commit message against .mindtape/config.toml.
          inputs.mindtape.packages.${system}.default
          inputs.outdatty.packages.${system}.default
          inputs.tola.packages.${system}.default
        ]
        ++ (with pkgs; [
          rustc
          cargo
          cargo-machete
          cargo-tarpaulin
          clippy
          rustfmt
          # `just check-changelog-history` compares CHANGELOG.md against what
          # each `v*` tag shipped, so git is a gate tool here and not merely
          # the thing the checkout arrived through. Pinned like the rest, so
          # the gate names `nixpkgs-tools` correctly.
          git
          jq
          just
          moreutils
          nixd
          pagefind
          rust-analyzer
          # tinymist bundles `typlite` (`$out/bin/typlite`) — the binary
          # docs/generate-md.sh runs to render the docs/src/*.typ sources into
          # the repo-root Markdown. Pulled in for that one binary, not for
          # tinymist's LSP; the closure is large but prebuilt in the nixpkgs
          # cache. Pin note: tinymist's embedded Typst must match the `typst`
          # below, or a source renders under one compiler and is queried
          # under another.
          tinymist
          typst
          # The Typst formatter `just fmt` runs after `cargo fmt`, so
          # editor-on-save and `just fmt-check` stay byte-identical.
          typstyle
          # `wt` forks and lands worktrees: `just fork` and `just land` run
          # it, and .config/wt.toml holds the hooks it fires.
          worktrunk
          # flock, for the www/generated/ writers (see www/generate.sh).
          util-linux
          yq
        ]);
        # Wire the tracked hooks (.githooks/) on every shell entry, so a
        # fresh clone's first `nix develop` or direnv load installs them.
        # Quiet: it would otherwise print on every shell a contributor opens.
        shellHook = ''
          just install-hooks > /dev/null 2>&1
        '';
      };
    };
}
