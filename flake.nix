{
  description = "Rusty — independent native Spotify client";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
      pkgsFor = system: nixpkgs.legacyPackages.${system};
      version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;

      rustyFor = system:
        let
          pkgs = pkgsFor system;
          inherit (pkgs) lib;
          runtimeLibs = with pkgs; [
            alsa-lib
            fontconfig
            freetype
            libGL
            libX11
            libXcursor
            libXi
            libXinerama
            libXrandr
            libxkbcommon
            openssl
            vulkan-loader
            wayland
            zlib
            zstd
          ];
        in
        pkgs.rustPlatform.buildRustPackage {
          pname = "rusty";
          inherit version;
          src = self;

          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [ "--workspace" ];
          doCheck = false;
          # The build has no repository to ask.
          env.RUSTY_COMMIT = self.shortRev or self.dirtyShortRev or "";

          nativeBuildInputs = with pkgs; [
            pkg-config
            makeWrapper
          ];
          buildInputs = with pkgs; [
            alsa-lib
            fontconfig
            freetype
            libGL
            libX11
            libxkbcommon
            openssl
            vulkan-loader
            wayland
            zlib
            zstd
          ];

          postInstall = ''
            install -Dm644 assets/rusty_logo.png \
              $out/share/icons/hicolor/512x512/apps/io.github.execnakin.Rusty.png
            install -Dm644 packaging/linux/io.github.execnakin.Rusty.desktop \
              $out/share/applications/io.github.execnakin.Rusty.desktop
            install -Dm644 packaging/linux/io.github.execnakin.Rusty.metainfo.xml \
              $out/share/metainfo/io.github.execnakin.Rusty.metainfo.xml

            wrapProgram $out/bin/Rusty \
              --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath runtimeLibs}
          '';

          meta = with lib; {
            description = "Independent native Spotify client with a Liquid Glass UI";
            homepage = "https://github.com/Davidonchik/rustify";
            license = with licenses; [ mit cc-by-nc-sa-40 ];
            platforms = platforms.linux;
            mainProgram = "Rusty";
          };
        };
    in
    {
      packages = forAllSystems (system:
        let rusty = rustyFor system;
        in {
          default = rusty;
          inherit rusty;
        });

      apps = forAllSystems (system:
        let rusty = rustyFor system;
        in {
          default = {
            type = "app";
            program = "${rusty}/bin/Rusty";
          };
        });

      devShells = forAllSystems (system:
        let
          pkgs = pkgsFor system;
          rusty = rustyFor system;
        in {
          default = pkgs.mkShell {
            inputsFrom = [ rusty ];
          };
        });

      overlays.default = final: prev: {
        rusty = rustyFor final.stdenv.hostPlatform.system;
      };
    };
}
