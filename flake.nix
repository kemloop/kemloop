{
  description = "Kemloop: reproducible development environment and builds";

  # Inputs are pinned by flake.lock. Update them with `nix flake update`
  # in a dedicated pull request and record it in CHANGELOG.md.
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
    # Provides the exact Rust release named in rust-toolchain.toml,
    # so Nix, rustup and CI all use the same compiler.
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, rust-overlay }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f system);
      perSystem = system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };
        toolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        rustPlatform = pkgs.makeRustPlatform {
          cargo = toolchain;
          rustc = toolchain;
        };

        # Only the files Cargo needs, so documentation edits do not change the build.
        src = pkgs.lib.fileset.toSource {
          root = ./.;
          fileset = pkgs.lib.fileset.unions [
            ./Cargo.toml
            ./Cargo.lock
            ./crates
            ./app/rust
            ./spec/test-vectors
          ];
        };

        kemloop-cli = rustPlatform.buildRustPackage {
          pname = "kemloop-cli";
          version = "0.0.1";
          inherit src;
          cargoLock.lockFile = ./Cargo.lock;
          # Build and test only the shipped crates; the liboqs interop tests run in CI.
          cargoBuildFlags = [ "-p" "kemloop-cli" ];
          cargoTestFlags = [ "-p" "pq-crypto" "-p" "kemloop-cli" ];
          # AWS-LC (the TLS crypto behind libp2p QUIC) is built from the sources
          # pinned in Cargo.lock. nixpkgs' cargo hook asks for a system AWS-LC,
          # whose library name aws-lc-sys does not recognise; override it here.
          preBuild = ''
            export AWS_LC_SYS_USE_SYSTEM=0
          '';
          meta = {
            description = "Kemloop command-line tool";
            homepage = "https://github.com/kemloop/kemloop";
            license = pkgs.lib.licenses.asl20;
            mainProgram = "kemloop";
          };
        };

        # The chain node. Only chain/ is part of the source; the Go tests run
        # in CI (they read spec/test-vectors and open network ports).
        kemloopd = pkgs.buildGoModule {
          pname = "kemloopd";
          version = "0.0.1";
          src = pkgs.lib.fileset.toSource {
            root = ./chain;
            fileset = pkgs.lib.fileset.difference ./chain (pkgs.lib.fileset.maybeMissing ./chain/build);
          };
          # Hash of the Go module dependencies pinned in chain/go.sum. When
          # go.sum changes, set it to pkgs.lib.fakeHash, run
          # `nix build .#kemloopd` and copy the hash it prints.
          vendorHash = "sha256-xa/lC+JX3sJq98Id9ebEIKmYfuiVmFQc2/t0bFJuqXI=";
          subPackages = [ "cmd/kemloopd" ];
          doCheck = false;
          ldflags = [ "-s" "-w" ];
          meta = {
            description = "Kemloop chain node";
            homepage = "https://github.com/kemloop/kemloop";
            license = pkgs.lib.licenses.asl20;
            mainProgram = "kemloopd";
          };
        };
      in {
        packages = {
          inherit kemloop-cli kemloopd;
          default = kemloop-cli;
        };

        checks = { inherit kemloop-cli; };

        devShells.default = pkgs.mkShell {
          # Sets LIBCLANG_PATH and the C include paths that bindgen needs to
          # build liboqs bindings (pq-crypto-interop) independently of the host.
          nativeBuildInputs = [ pkgs.rustPlatform.bindgenHook ];
          packages = [
            toolchain
            pkgs.cargo-deny
            pkgs.cargo-audit
            pkgs.go
            pkgs.gopls
            pkgs.govulncheck
            pkgs.protobuf
            pkgs.buf
            pkgs.clang
            pkgs.cmake # liboqs (interop tests), rocksdb, aws-lc-rs
            pkgs.pkg-config
            (pkgs.python3.withPackages (ps: [ ps.blake3 ps.cryptography ps.networkx ]))
            pkgs.mdbook
            pkgs.tamarin-prover # formal/tamarin
            pkgs.quint          # formal/quint
          ];
        };

        formatter = pkgs.nixpkgs-fmt;
      };
      all = forAllSystems perSystem;
    in {
      packages = nixpkgs.lib.mapAttrs (_: v: v.packages) all;
      checks = nixpkgs.lib.mapAttrs (_: v: v.checks) all;
      devShells = nixpkgs.lib.mapAttrs (_: v: v.devShells) all;
      formatter = nixpkgs.lib.mapAttrs (_: v: v.formatter) all;
    };
}
