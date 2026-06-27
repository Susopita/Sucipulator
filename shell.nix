{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  # Definimos las herramientas que necesitas en tu entorno
  buildInputs = with pkgs; [
    git
    helix
    pnpm
    nodejs
    rustc
    cargo
    rustfmt
    clippy
    rust-analyzer
    typst
  ];

  # (Opcional) Script que se ejecuta automáticamente al entrar al entorno
  shellHook = ''
    echo "========================================="
    echo "🚀 Entorno de desarrollo temporal listo."
    echo "📦 Herramientas disponibles: make, iverilog, hx (helix), cargo, rustc, typst"
    echo "========================================="
  '';
}
