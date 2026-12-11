# bloch — estate memory-promotion MCP server (Bloch sphere gate) — reproducible dev environment via Nix flake.
#
# BLOCKED (package build): Cargo.lock is gitignored and untracked in this repo, so crane cannot vendor from a tracked lock inside the sandbox. Landing a generated Cargo.lock is outside this rollout's file scope; the package build lands when the repo tracks its lock.
# What this flake does provide today: a pinned devShell with the
# toolchain and native inputs the build needs, and a flake check that
# builds that shell. `nix flake check` is the gate; cargo on the host
# remains the build path until the blocker clears.
#
# Estate pins: nixpkgs pinned to the same revision across the estate
# (proven by phlow's flake.lock, 2026-12-02).
#
# Journal tranche (design: docs/journal.md §9, 2026-12-10): the
# devShell also pins rust-analyzer, the scip-rust indexer, so
# anchor semantics are indexer-version-stable across machines
# and time. The record-seal checker pin is a NAMED GAP: the
# checker (record_seal_check, ~/workspace/record-integrity-
# 20261209/checker/) has no fetchable repo home yet, so it
# cannot be a flake input; the pin lands when it gets one.
# scip-lua is likewise not in nixpkgs; Lua repos take it as a
# flake input from its own home (diver precedent).
{
  description = "bloch — estate memory-promotion MCP server (Bloch sphere gate)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      devShell = pkgs.mkShell {
        nativeBuildInputs = with pkgs; [
          pkg-config
          cargo
          rustc
          rustfmt
          clippy
          rust-analyzer
        ];
        buildInputs = with pkgs; [ ];
      };
    in
    {
      devShells.${system}.default = devShell;

      checks.${system}.devShell = devShell;
    };
}
