// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "TertautSDK",
    platforms: [.macOS(.v13), .iOS(.v16)],
    products: [
        .library(name: "TertautSDK", targets: ["TertautSDK"]),
    ],
    targets: [
        .systemLibrary(name: "CTertautFFI", path: "Sources/CTertautFFI"),
        .target(name: "TertautSDK", dependencies: ["CTertautFFI"], path: "Sources/TertautSDK"),
    ]
)
