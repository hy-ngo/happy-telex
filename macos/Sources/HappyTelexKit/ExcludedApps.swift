/// SPEC 6, rule 4: apps where Happy Telex is fully passive. Matched by
/// bundle id. This is the built-in default; the user's changes from the
/// menu are kept in `ExcludedAppsStore` (D37).
public enum ExcludedApps {
    public static let defaults: Set<String> = [
        // Terminals
        "com.apple.Terminal",
        "com.googlecode.iterm2",
        "dev.warp.Warp-Stable",
        "io.alacritty",
        "org.alacritty",
        "net.kovidgoyal.kitty",
        "com.github.wez.wezterm",
        "com.mitchellh.ghostty",
        "co.zeit.hyper",
        "com.raphaelamorim.rio",
        // Password managers
        "com.apple.keychainaccess",
        "com.apple.Passwords",
        "com.1password.1password",
        "com.agilebits.onepassword7",
        "com.bitwarden.desktop",
        "org.keepassxc.keepassxc",
        "com.lastpass.LastPass",
        "in.sinew.Enpass-Desktop",
    ]
}
