// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathSolar",
    products: [
        .library(name: "RiceMathSolar", targets: ["RiceMathSolar"]),
        .executable(name: "RiceMathSolarExample", targets: ["RiceMathSolarExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathSolar", path: "Sources/CRiceMathSolar"),
        .target(name: "RiceMathSolar", dependencies: ["CRiceMathSolar"]),
        .executableTarget(name: "RiceMathSolarExample", dependencies: ["RiceMathSolar"]),
        .testTarget(
            name: "RiceMathSolarTests",
            dependencies: ["RiceMathSolar"],
            path: "tests/RiceMathSolarTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
