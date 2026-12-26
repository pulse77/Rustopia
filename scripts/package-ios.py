"""Package the iOS arm64 executable for personal sideloading (no Apple signing)."""
import plistlib
import stat
import sys
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

binary, output = map(Path, sys.argv[1:])
assert binary.is_file(), f"missing executable: {binary}"
root = "Payload/GrowtopiaRewrite.app/"
executable = "GrowtopiaRewrite"
info = {
    "CFBundleDisplayName": "Growtopia Rewrite",
    "CFBundleName": "GrowtopiaRewrite",
    "CFBundleExecutable": executable,
    "CFBundleIdentifier": "personal.growtopia.rewrite",
    "CFBundlePackageType": "APPL",
    "CFBundleInfoDictionaryVersion": "6.0",
    "CFBundleShortVersionString": "0.1.0",
    "CFBundleVersion": "1",
    "CFBundleSupportedPlatforms": ["iPhoneOS"],
    "LSRequiresIPhoneOS": True,
    "MinimumOSVersion": "16.0",
    "UIDeviceFamily": [1, 2],
    "UIRequiredDeviceCapabilities": ["arm64", "metal"],
    "UISupportedInterfaceOrientations": [
        "UIInterfaceOrientationLandscapeLeft",
        "UIInterfaceOrientationLandscapeRight",
    ],
    "UISupportedInterfaceOrientations~ipad": [
        "UIInterfaceOrientationLandscapeLeft",
        "UIInterfaceOrientationLandscapeRight",
    ],
    "UIRequiresFullScreen": True,
    "UILaunchScreen": {},
    "UIFileSharingEnabled": True,
    "LSSupportsOpeningDocumentsInPlace": True,
    "NSLocalNetworkUsageDescription": "Connect to your own test server on your Wi-Fi network.",
}
with ZipFile(output, "w", compression=ZIP_DEFLATED) as archive:
    entry = ZipInfo(root + executable)
    entry.create_system = 3
    entry.external_attr = (stat.S_IFREG | 0o755) << 16
    archive.writestr(entry, binary.read_bytes(), compress_type=ZIP_DEFLATED)
    archive.writestr(root + "Info.plist", plistlib.dumps(info))
with ZipFile(output) as archive:
    assert archive.testzip() is None
    assert plistlib.loads(archive.read(root + "Info.plist")) == info
    assert archive.getinfo(root + executable).external_attr >> 16 & 0o111
print(f"{output.name}: {output.stat().st_size:,} bytes")
