name := 'cosmic-greeter'

# Commit of pop-os/cosmic-greeter this source is based on
upstream := '55719f9'

rootdir := ''
prefix := '/usr/local'

# Set to 1 to install even if the packaged version does not match
FORCE := env('FORCE', '')

cargo-target-dir := env('CARGO_TARGET_DIR', 'target')
bin-src := cargo-target-dir / 'release' / name
bin-dst := clean(rootdir / prefix / 'bin' / name)
original := clean(rootdir / 'usr/bin' / name)

# Default recipe, runs `just build-release`
default: build-release

# Compile with the release profile
build-release *args:
    cargo build --release {{args}}

# Run clippy
check *args:
    cargo clippy --all-features {{args}}

# Run the tests
test *args:
    cargo test --lib {{args}}

# Preview the login screen in a window (the password is "password"; the power buttons are real)
mock:
    cargo build --release --example server
    cd '{{cargo-target-dir}}' && cosmic-comp release/examples/server

# Install the built binary next to the original, not over it (run with sudo)
install:
    #!/bin/sh
    set -eu
    if [ ! -f '{{bin-src}}' ]; then
        echo "error: {{bin-src}} not found. Run 'just build-release' first, without sudo." >&2
        exit 1
    fi
    if [ ! -x '{{original}}' ]; then
        echo "error: {{original}} not found. Without the original there is nothing to fall back to." >&2
        exit 1
    fi
    # The greeter reads user data from the packaged cosmic-greeter-daemon, so both must match.
    version=$(dpkg-query -W -f '${Version}' {{name}} 2>/dev/null || true)
    case "$version" in
        *{{upstream}}*) ;;
        *)
            echo "This source is based on {{name}} commit {{upstream}}, but the installed package is: ${version:-unknown}" >&2
            if [ '{{FORCE}}' != 1 ]; then
                echo "error: versions do not match. To install anyway: sudo just FORCE=1 install" >&2
                exit 1
            fi
            echo "FORCE=1 is set, installing anyway." >&2
            ;;
    esac
    install -Dm0755 '{{bin-src}}' '{{bin-dst}}'
    echo "Installed {{bin-dst}}"

# Remove the installed binary, so the original is used again (run with sudo)
uninstall:
    rm -f '{{bin-dst}}'
