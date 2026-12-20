// Bettet Symbol, Versionsinfo und Manifest in die Subathon-Tool.exe ein.

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0" xmlns:asmv3="urn:schemas-microsoft-com:asm.v3">
  <assemblyIdentity type="win32" name="areadox.SubathonTool" version="1.0.0.0" processorArchitecture="*"/>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
        processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <asmv3:application>
    <asmv3:windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </asmv3:windowsSettings>
  </asmv3:application>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>
"#;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=web");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon_with_id("assets/icon.ico", "1");
    res.set_language(0x0407); // Deutsch
    res.set("ProductName", "Subathon-Tool");
    res.set(
        "FileDescription",
        "Subathon-Tool - Subathon-Timer für OBS und Streamer.bot",
    );
    res.set("CompanyName", "areadox");
    res.set("LegalCopyright", "Copyright (C) 2026 areadox");
    res.set("OriginalFilename", "Subathon-Tool.exe");
    res.set("InternalName", "Subathon-Tool");
    res.set_manifest(MANIFEST);
    res.compile()
        .expect("Windows-Ressourcen konnten nicht eingebettet werden");
}
