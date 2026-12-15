{
  lib,
  rustPlatform,
  fetchFromGitea,
}:

rustPlatform.buildRustPackage {
  pname = "wl-cross-domain-proxy";
  version = "0.1.0-unstable-2026-01-29";

  src = fetchFromGitea {
    domain = "codeberg.org";
    owner = "drakulix";
    repo = "wl-cross-domain-proxy";
    rev = "c6ce1ca89fb4d6f4f18d3aaf88324d40d4589177";
    hash = "sha256-ydyT4DFzWzhzOZR591UOgLjVQt/v6hRSNjzM3QtohlU=";
  };

  patches = [
    ./fix-advertised-versions.patch
  ];

  cargoHash = "sha256-k3dmxIuCQoOrn/VwauTdzuRw/XKQB6LPLgO5ql0rE7E=";

  meta = {
    description = "Simple proxy for the wayland protocol across virtio-gpu cross-domain context";
    homepage = "https://codeberg.org/drakulix/wl-cross-domain-proxy";
    license = lib.licenses.mit;
    mainProgram = "wl-cross-domain-proxy";
    platforms = lib.platforms.linux;
  };
}
