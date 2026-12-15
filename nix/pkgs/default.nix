{ pkgs, ... }:

rec {
  default = contain;
  contain-unwrapped = pkgs.rustPlatform.buildRustPackage {
    pname = "contain-unwrapped";
    version = "0.1.0";
    src = ../..;
    cargoLock.lockFile = ../../Cargo.lock;
  };
  contain = pkgs.lib.makeOverridable ({ cloud-hypervisor, crosvm }: (pkgs.runCommand "contain" {
    buildInputs = [ pkgs.makeWrapper ];
    meta.mainProgram = "contain";
  } ''
    makeWrapper ${contain-unwrapped}/bin/contain $out/bin/contain \
      --set PATH ${pkgs.lib.makeBinPath [ cloud-hypervisor crosvm pkgs.virtiofsd ]}
  '')) {
    cloud-hypervisor = cloud-hypervisor-graphics;
    crosvm = crosvm-gpu-only;
  };
  containd = (pkgs.runCommand "containd" {
    buildInputs = [ pkgs.makeWrapper ];
    meta.mainProgram = "containd";
  } ''
    makeWrapper ${contain-unwrapped}/bin/containd $out/bin/containd \
      --set PATH ${pkgs.lib.makeBinPath [ pkgs.iproute2 ]}
  '');

  cloud-hypervisor-graphics = import ./cloud-hypervisor-graphics pkgs;
  crosvm-gpu-only = import ./crosvm-gpu-only pkgs;
  wl-cross-domain-proxy = pkgs.callPackage ./wl-cross-domain-proxy { };
}
