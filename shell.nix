# Środowisko deweloperskie: `nix-shell` w katalogu projektu.
# Wersja nixpkgs jest przypięta, bo wasm-bindgen-cli musi pasować do biblioteki w Cargo.toml.
{
  pkgs ? import (fetchTarball {
    url = "https://github.com/NixOS/nixpkgs/archive/23bf3288d87fd6d46b0f2ef6e7050b770839f5d6.tar.gz";
    sha256 = "0cggrqwjrvj94v1wdg914z9qcs055ikcm8wygdiv11gxyrvbh59p";
  }) { },
}:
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
