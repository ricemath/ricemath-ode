// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathOde",
    products: [
        .library(name: "RiceMathOde", targets: ["RiceMathOde"]),
        .executable(name: "RiceMathOdeExample", targets: ["RiceMathOdeExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathOde", path: "Sources/CRiceMathOde"),
        .target(name: "RiceMathOde", dependencies: ["CRiceMathOde"], path: "Sources/RiceMathOde"),
        .executableTarget(
            name: "RiceMathOdeExample",
            dependencies: ["RiceMathOde"],
            path: "Sources/RiceMathOdeExample"
        ),
        .testTarget(
            name: "RiceMathOdeTests",
            dependencies: ["RiceMathOde", "CRiceMathOde"],
            path: "tests/RiceMathOdeTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
