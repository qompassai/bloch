# bloch-module.nix — the wannier-style bloch flake module.
#
# Vendored from qompassai/bloch (design: docs/journal.md §9).
# A consuming repo imports this file with its pinned bloch
# package and its own source, and merges the result into its
# per-system flake outputs, giving every repo the same bloch
# surface:
#
#   apps.bloch-promote    the MCP server (the promote face),
#                         run from the repo root:
#                           nix run .#bloch-promote
#   apps.bloch-summary    regenerate bloch-summary.md and
#                         bloch-last.json FROM the journal:
#                           nix run .#bloch-summary
#   apps.bloch-staleness  anchor staleness report:
#                           nix run .#bloch-staleness -- \
#                             --base-index a.scip --head-index b.scip
#   packages.journalSummary
#                         the journal-derived section of
#                         bloch-summary.md as a pure derivation
#                         (the section is byte-stable by
#                         design; the summary's legacy
#                         Generated:/timestamp fields are not
#                         part of this output).
#   packages.scipIndex    (only when cargoVendor is given)
#                         the repo's SCIP index, built by the
#                         pinned rust-analyzer from the same
#                         tree the journal checks run against.
#   checks.journalVerify  journal validity as a flake check:
#                         entry hashes verify, the seal chain
#                         is intact, fold digests match; when
#                         scipIndex is present, every anchor
#                         must also resolve against the
#                         same-tree index (self-vs-self
#                         staleness: anything but UNCHANGED
#                         fails the check by name).
#
# Usage in a consumer flake:
#
#   blochMod = import ./nix/bloch-module.nix {
#     inherit pkgs;
#     bloch = blochPkg;        # a package providing bin/bloch
#     src = self;              # the consumer's own source
#     cargoVendor = null;      # or a cargo vendor derivation
#   };
#   # then merge blochMod.apps / .packages / .checks into the
#   # per-system outputs.
#
# The module never writes into the consumer's tracked tree:
# apps run against the working tree (that is their job — the
# journal is a tracked artefact), derivations work on copies.
{ pkgs, bloch, src, cargoVendor ? null, scipIndex ? null }:
let
  blochBin = "${bloch}/bin/bloch";

  mkApp = name: runtimeInputs: text:
    let
      script = pkgs.writeShellApplication {
        inherit name runtimeInputs text;
      };
    in
    {
      type = "app";
      program = "${script}/bin/${name}";
    };

  # A writable copy of the consumer tree for derivations.
  treeCopy = ''
    cp -r ${src} $TMPDIR/tree
    chmod -R u+w $TMPDIR/tree
    cd $TMPDIR/tree
  '';
in
{
  apps = {
    bloch-promote = mkApp "bloch-promote" [ ] ''
      exec ${blochBin} serve --root "$PWD"
    '';
    bloch-summary = mkApp "bloch-summary" [ ] ''
      exec ${blochBin} --root "$PWD" --update-memory
    '';
    bloch-staleness = mkApp "bloch-staleness" [ ] ''
      exec ${blochBin} journal --root "$PWD" staleness "$@"
    '';
  };

  packages = {
    journalSummary = pkgs.stdenv.mkDerivation {
      name = "bloch-journal-summary";
      inherit src;
      dontUnpack = true;
      buildPhase = ''
        ${treeCopy}
        ${blochBin} --root $TMPDIR/tree --update-memory
        # The journal section is the tail of the summary by
        # construction; it is the deterministic, journal-pure
        # part of the artefact.
        awk '/^## Journal/{found=1} found' \
          .ai/memory/bloch-summary.md > $TMPDIR/section.md
        test -s $TMPDIR/section.md
      '';
      installPhase = ''
        cp $TMPDIR/section.md $out
      '';
    };
  } // pkgs.lib.optionalAttrs (cargoVendor != null) {
    scipIndex = pkgs.stdenv.mkDerivation {
      name = "bloch-scip-index";
      inherit src;
      dontUnpack = true;
      nativeBuildInputs = [ pkgs.rust-analyzer pkgs.cargo pkgs.rustc ];
      buildPhase = ''
        ${treeCopy}
        mkdir -p .cargo
        printf '[source.crates-io]\nreplace-with = "vendored-sources"\n[source.vendored-sources]\ndirectory = "%s"\n' "${cargoVendor}" > .cargo/config.toml
        rust-analyzer scip . --output index.scip
      '';
      installPhase = ''
        cp index.scip $out
      '';
    };
  };

  checks = {
    journalVerify = pkgs.stdenv.mkDerivation {
      name = "bloch-journal-verify";
      inherit src;
      dontUnpack = true;
      buildPhase = ''
        ${treeCopy}
        ${blochBin} journal --root $TMPDIR/tree verify
        ${pkgs.lib.optionalString (scipIndex != null) ''
          # Anchors must resolve against the index built
          # from this same tree: self-vs-self staleness may
          # only report UNCHANGED (design §9 gate 5).
          report=$(${blochBin} journal --root $TMPDIR/tree staleness \
            --base-index ${scipIndex} \
            --head-index ${scipIndex})
          echo "$report"
          bad=$(echo "$report" | grep -E '^  ' | grep -vE 'UNCHANGED' || true)
          if [ -n "$bad" ]; then
            echo "journal anchor check failed:" >&2
            echo "$bad" >&2
            exit 1
          fi
        ''}
      '';
      installPhase = ''
        touch $out
      '';
    };
  };
}
