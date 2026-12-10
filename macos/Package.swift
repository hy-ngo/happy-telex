// swift-tools-version:5.9
// Happy Telex macOS shell (SPEC section 6 and 7, issue P2-01).
//
// Build the Rust core first (`cargo build --release` in the repo root), then
// `swift build` here. `scripts/build-mac.sh` (repo root) does both.
import Foundation
import PackageDescription

// The core's static library is built by Cargo into <repo>/target/release.
let repoRoot = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent()
    .deletingLastPathComponent()
let coreLibDir = repoRoot.appendingPathComponent("target/release").path

let package = Package(
    name: "HappyTelex",
    platforms: [.macOS(.v12)],
    products: [
        .executable(name: "HappyTelex", targets: ["HappyTelex"]),
    ],
    targets: [
        // The C interface of the Rust core (core/include/happy_telex.h).
        .systemLibrary(name: "CHappyTelex", path: "Sources/CHappyTelex"),
        // Logic that does not touch the OS: engine wrapper, key mapping,
        // injection plan, learned-words file. Unit tested.
        .target(
            name: "HappyTelexKit",
            dependencies: ["CHappyTelex"],
            linkerSettings: [.unsafeFlags(["-L", coreLibDir])]
        ),
        // The background app: event tap, injection, safety rules.
        .executableTarget(
            name: "HappyTelex",
            dependencies: ["HappyTelexKit"],
            linkerSettings: [
                .unsafeFlags(["-L", coreLibDir]),
                .linkedFramework("AppKit"),
                .linkedFramework("ApplicationServices"),
                .linkedFramework("Carbon"),
            ]
        ),
        .testTarget(
            name: "HappyTelexKitTests",
            dependencies: ["HappyTelexKit"],
            linkerSettings: [.unsafeFlags(["-L", coreLibDir])]
        ),
    ]
)
