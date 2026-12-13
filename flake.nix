{
  description = "ML-KEM Network: reproducible development environment";
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };
  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let pkgs = import nixpkgs { inherit system; };
      in {
        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            rustc cargo clippy rustfmt cargo-deny cargo-audit
            go gopls
            protobuf buf
            clang cmake pkg-config   # rocksdb, aws-lc-rs
            python3 python3Packages.networkx
            mdbook
          ];
        };
      });
}
