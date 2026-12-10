/// SPEC 6, rule 4: apps where Happy Telex is fully passive. Matched by
/// bundle id. Editing the list from the menu is P2-02; until then this is
/// the built-in default and nothing is stored.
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
