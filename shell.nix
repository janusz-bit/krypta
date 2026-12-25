# Środowisko projektu: `nix-shell` w katalogu głównym.
# Wersja nixpkgs i kompilator Blood są przypięte; numer Blood musi być ten sam co w workspace.blood.
{
  pkgs ? import (fetchTarball {
    url = "https://github.com/NixOS/nixpkgs/archive/23bf3288d87fd6d46b0f2ef6e7050b770839f5d6.tar.gz";
    sha256 = "0cggrqwjrvj94v1wdg914z9qcs055ikcm8wygdiv11gxyrvbh59p";
  }) { },
}:
let
  blood = pkgs.stdenv.mkDerivation rec {
    pname = "blood";
    version = "0.0.22";
    src = pkgs.fetchurl {
      url = "https://github.com/anomalyco/blood/releases/download/v${version}/blood-${version}-linux-x86_64.tar.gz";
      sha256 = "f2189452575967f00d754e8a9c67dc6a915f9d8e8110b65514dcf52547e20b7b";
    };
    sourceRoot = ".";
    # Bez łatania pliku: kompilator przyjmuje bibliotekę standardową tylko od samego siebie i poznaje to
    # po skrócie. Na NixOS uruchamia go nix-ld, na innych systemach zwykły program ładujący.
    dontFixup = true;
    installPhase = ''
      mkdir -p $out/lib/blood $out/bin
      cp -r . $out/lib/blood/
      ln -s $out/lib/blood/blood $out/bin/blood
    '';
  };
in
pkgs.mkShellNoCC {
  packages = [
    blood
    pkgs.clang
    pkgs.lld
    pkgs.binaryen
    # Do końca przenosin: stary klient i serwer w Rust.
    pkgs.rustc
    pkgs.cargo
    pkgs.clippy
    pkgs.rustfmt
    pkgs.wasm-bindgen-cli
    pkgs.nodejs
  ];
  # Powłoka daje dokładnie tę wersję, więc Blood nie ma szukać ani pobierać innej.
  BLOOD_TOOLCHAIN = "local";
  # Bez tego Blood znajduje na PATH surowego clanga bez ścieżek do bibliotek i nie umie linkować.
  BLOOD_CC = "${pkgs.clang}/bin/clang";
}
