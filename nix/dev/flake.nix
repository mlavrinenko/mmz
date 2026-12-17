# The dev shell's own inputs. The root flake's `dev` partition reads them
# through flake-parts, so they live in this lock and never in the root one,
# which every flake that takes mmz as an input copies. Nothing here is built
# from this flake: update an input with
# `nix flake update --flake ./nix/dev <input>`.
{
  inputs = {
    # Own nixpkgs pin (no follows) so the published cache hits.
    cargo-crap-nix.url = "github:mlavrinenko/cargo-crap-nix";
    # QA tools direct from their own flakes, never through qahq: qahq would
    # pull every tool into the lock, including a copy of mmz itself.
    ejectest = {
      url = "github:mlavrinenko/ejectest";
      # Used only by ejectest's own dev shell; cut the qahq dependency.
      inputs.qahq.follows = "";
    };
    linecop.url = "github:mlavrinenko/linecop";
    # Published mindtape, not the sibling working tree.
    mindtape.url = "github:mlavrinenko/mindtape";
    outdatty = {
      url = "github:mlavrinenko/outdatty";
      # Used only by outdatty's own dev shell; cut the qahq dependency.
      inputs.qahq.follows = "";
    };
    # Typst-native static site generator that builds the docs under www/.
    tola.url = "github:tola-rs/tola-ssg/v0.7.1";
  };

  outputs = _: { };
}
