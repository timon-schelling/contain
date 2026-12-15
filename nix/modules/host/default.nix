self: { config, lib, pkgs, ... }:

let
  cfg = config.contain.host;
in
{
  options.contain.host = {
    enable = lib.mkEnableOption "contain host module";
    package = lib.mkOption {
      type = lib.types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.contain;
    };
    network = {
      enable = lib.mkEnableOption "contain host network configuration";
      bridgeName = lib.mkOption {
        type = lib.types.str;
        default = "contain-bridge";
        description = "Name of the bridge interface that contain vms will connect to";
      };
    };
  };

  config = lib.mkMerge [
    (lib.mkIf (cfg.enable) {
      environment.systemPackages = [
        cfg.package
      ];
      systemd.services."containd" = {
        enable = true;
        description = "contain daemon";
        wantedBy = [ "multi-user.target" ];
        serviceConfig = {
          Type = "simple";
          ExecStart = "${lib.getExe self.packages.${pkgs.stdenv.hostPlatform.system}.containd}";
          Restart = "always";
        };
      };
    })
    (lib.mkIf (cfg.enable && cfg.network.enable) {
      systemd.network = {
        networks."11-contain-vm-all" = {
          matchConfig.Name = "contain-*";
          networkConfig.Bridge = cfg.network.bridgeName;
        };
      };
    })
  ];
}
