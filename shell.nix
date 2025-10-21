{
  pkgs ? import <nixpkgs> { },
}:
pkgs.mkShellNoCC {
  # name = "";
  packages = with pkgs; [
    bacon
    cargo
    clippy
    git
    lldb
    rustc
    (rustfmt.override { asNightly = true; })
    rust-analyzer
    gcc
  ];
}
