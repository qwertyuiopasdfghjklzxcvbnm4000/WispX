{
  description = "WispX, push-to-talk dictation with ChatGPT";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      inherit (nixpkgs) lib;
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
    in
    {
      packages = lib.genAttrs systems (system: {
        default = self.packages.${system}.wispx;
        wispx = nixpkgs.legacyPackages.${system}.callPackage ./nix/package.nix { };
      });
    };
}
