use auto_launch::{AutoLaunchBuilder, LinuxLaunchMode, MacOSLaunchMode, WindowsEnableMode};

#[test]
fn platform_settings_remain_readable_on_every_target() {
    let mut builder = AutoLaunchBuilder::new();
    builder
        .set_macos_launch_mode(MacOSLaunchMode::AppleScript)
        .set_bundle_identifiers(&["com.example.app"])
        .set_agent_extra_config("<key>KeepAlive</key><true/>")
        .set_windows_enable_mode(WindowsEnableMode::CurrentUser)
        .set_linux_launch_mode(LinuxLaunchMode::Systemd);

    let AutoLaunchBuilder {
        macos_launch_mode,
        bundle_identifiers,
        agent_extra_config,
        windows_enable_mode,
        linux_launch_mode,
        app_name: _,
        app_path: _,
        args: _,
    } = builder;
    assert_eq!(macos_launch_mode, MacOSLaunchMode::AppleScript);
    assert_eq!(bundle_identifiers.unwrap(), ["com.example.app"]);
    assert_eq!(
        agent_extra_config.as_deref(),
        Some("<key>KeepAlive</key><true/>")
    );
    assert_eq!(windows_enable_mode, WindowsEnableMode::CurrentUser);
    assert_eq!(linux_launch_mode, LinuxLaunchMode::Systemd);
}
