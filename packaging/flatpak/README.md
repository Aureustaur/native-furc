# Flatpak

> See also the [Native Furcadia Wiki](https://github.com/Aureustaur/native-furcadia/wiki) and the [Flatpak Installation Guide](https://github.com/Aureustaur/native-furcadia/wiki/Installation#flatpak-linux).

The local Flatpak manifest builds the current working tree with the Freedesktop
26.08 runtime. Its Rust dependencies are pinned in cargo-sources.json, so the
build does not need network access. The app's XDG config and data remain inside
Flatpak's per-application directories.

For a Flathub submission, the source entry must be changed from the local
directory to a pinned upstream tag and commit after these changes are merged and
released. Flathub builds should use immutable source revisions instead of local
directory sources.

## Build on CachyOS

Install flatpak and flatpak-builder, then add the Flathub remote if needed.
Run:

    flatpak remote-add --user --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
    flatpak install --user flathub org.freedesktop.Platform//26.08 org.freedesktop.Sdk//26.08 org.freedesktop.Sdk.Extension.rust-stable//26.08
    flatpak-builder --user --install --force-clean --install-deps-from=flathub build-dir packaging/flatpak/io.github.Aureustaur.FurcadiaNative.yml

The manifest grants Wayland with XWayland fallback, OpenGL, networking, audio,
portal URI handling, and the KDE StatusNotifier tray interface. It does not
grant broad access to the host home directory.

To build a standalone bundle instead of installing locally, run:

    flatpak-builder --force-clean --repo=repo build-dir packaging/flatpak/io.github.Aureustaur.FurcadiaNative.yml
    flatpak build-bundle repo FurcadiaNative.flatpak io.github.Aureustaur.FurcadiaNative

## Updating dependencies

After changing Cargo.lock, regenerate cargo-sources.json with the official
flatpak-cargo-generator.py from flatpak/flatpak-builder-tools/cargo. Commit the
generated file with the lock file change so Flathub builds stay offline and
reproducible.
