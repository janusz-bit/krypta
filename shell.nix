# Środowisko deweloperskie: `nix-shell` w katalogu projektu.
{ pkgs ? import <nixpkgs> { } }:
pkgs.mkShell {
  packages = with pkgs; [
    rustc
    cargo
    clippy
    rustfmt
    lld
    wasm-bindgen-cli
    binaryen
    nodejs
  ];
}
