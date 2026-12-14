{
  description = "Development environment for nvim-gpui";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
  };

  inputs.rust-overlay = {
    url = "github:oxalica/rust-overlay";
    inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs = { nixpkgs, rust-overlay, ... }:
    let
      systems = [
        "aarch64-darwin"
        "x86_64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];

      forAllSystems = nixpkgs.lib.genAttrs systems;
    in {
      devShells = forAllSystems (system:
        let
          pkgs = import nixpkgs { inherit system; overlays = [ rust-overlay.overlays.default ]; };
          linuxLibraries = with pkgs; [
              fontconfig
              freetype
              libGL
              libxcb
              libxkbcommon
              wayland
              libx11
              libxcursor
              libxi
              libxrandr
          ];
          nativeLibraries = with pkgs; [
            openssl
            pkg-config
          ];
          rimeStarterData = pkgs.rime-data;
        in {
          default = pkgs.mkShell {
            packages = with pkgs; [
              (rust-bin.stable."1.100.1".minimal.override { extensions = [ "rust-analyzer" "rustfmt" "clippy" ]; })
              cmake
              gh
              git
              gnumake
              just
              neovim
              imagemagick
              python3
              rimeStarterData
            ];

            buildInputs = nativeLibraries
              ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux linuxLibraries;

            RUST_BACKTRACE = "1";
            NVIM_APPNAME = "nvim-gpui";
            # Nix's Darwin linker environment can add libiconv even when the
            # final binary has no iconv symbol references. Remove unused
            # dylib load commands so distributable AppBundles do not depend
            # on the Nix store.
            RUSTFLAGS = pkgs.lib.optionalString
              pkgs.stdenv.hostPlatform.isDarwin
              "-C link-arg=-Wl,-dead_strip_dylibs";

            shellHook = ''
              export NVIM_GPUI_CACHE_DIR="$PWD/.cache"
              export NVIM_GPUI_CONFIG_DIR="$PWD/config"
              export NVIM_GPUI_IMAGEMAGICK="${pkgs.imagemagick}"
              # Runtime builders download the pinned official starter-data
              # archives by default. Set NVIM_GPUI_RIME_STARTER_DATA when a
              # complete local or custom data directory is desired.
              export PATH="$PWD/target/debug:$PWD/bin:$PATH"
              export NVIM_GPUI_NVIM="''${NVIM_GPUI_NVIM:-$(command -v nvim)}"
              export SNACKS_KITTY="''${SNACKS_KITTY:-1}"
              mkdir -p "$NVIM_GPUI_CONFIG_DIR/$NVIM_APPNAME" \
                "$NVIM_GPUI_CACHE_DIR/nvim-data" \
                "$NVIM_GPUI_CACHE_DIR/nvim-state" \
                "$NVIM_GPUI_CACHE_DIR/nvim-cache"
              export CARGO_TERM_COLOR=always
              echo "nvim-gpui development shell"
              echo "  cargo target $PWD/target (Cargo default)"
              echo "  cargo home   ~/.cargo (Cargo default)"
              echo "  temp         system default"
              echo "  nvim config  $NVIM_GPUI_CONFIG_DIR/$NVIM_APPNAME"
              echo "  image tools  $NVIM_GPUI_IMAGEMAGICK"
              echo "  gpvim        $PWD/target/debug/gpvim (after cargo build)"
              echo "  just check   type-check and verify formatting"
              echo "  just run     launch the GPUI application"
            '';
          };
        });
    };
}
