[CmdletBinding()]
param(
    [string]$FixtureRoot = (Join-Path $PSScriptRoot "..\third-party\fixtures\khronos-gltf-sample-assets")
)

$ErrorActionPreference = "Stop"

$revision = "2bac6f8c57bf471df0d2a1e8a8ec023c7801dddf"
$rawRoot = "https://raw.githubusercontent.com/KhronosGroup/glTF-Sample-Assets/$revision"
$fixtureRoot = [IO.Path]::GetFullPath($FixtureRoot)
$upstreamRoot = Join-Path $fixtureRoot "upstream"

$files = @(
    "LICENSES/CC0-1.0.txt",
    "LICENSES/CC-BY-4.0.txt",
    "Models/Triangle/LICENSE.md",
    "Models/Triangle/metadata.json",
    "Models/Triangle/README.body.md",
    "Models/Triangle/README.md",
    "Models/Triangle/glTF-Embedded/Triangle.gltf",
    "Models/Triangle/glTF/Triangle.bin",
    "Models/Triangle/glTF/Triangle.gltf",
    "Models/Triangle/screenshot/screenshot.png",
    "Models/Triangle/screenshot/simpleTriangle.png",
    "Models/Box/LICENSE.md",
    "Models/Box/metadata.json",
    "Models/Box/README.body.md",
    "Models/Box/README.md",
    "Models/Box/glTF-Binary/Box.glb",
    "Models/Box/glTF-Draco/Box.bin",
    "Models/Box/glTF-Draco/Box.gltf",
    "Models/Box/glTF-Embedded/Box.gltf",
    "Models/Box/glTF/Box.gltf",
    "Models/Box/glTF/Box0.bin",
    "Models/Box/screenshot/screenshot.png",
    "Models/BoxAnimated/LICENSE.md",
    "Models/BoxAnimated/metadata.json",
    "Models/BoxAnimated/README.body.md",
    "Models/BoxAnimated/README.md",
    "Models/BoxAnimated/glTF-Binary/BoxAnimated.glb",
    "Models/BoxAnimated/glTF/BoxAnimated.gltf",
    "Models/BoxAnimated/glTF/BoxAnimated0.bin",
    "Models/BoxInterleaved/LICENSE.md",
    "Models/BoxInterleaved/metadata.json",
    "Models/BoxInterleaved/README.body.md",
    "Models/BoxInterleaved/README.md",
    "Models/BoxInterleaved/glTF-Binary/BoxInterleaved.glb",
    "Models/BoxInterleaved/glTF/BoxInterleaved.bin",
    "Models/BoxInterleaved/glTF/BoxInterleaved.gltf",
    "Models/BoxVertexColors/LICENSE.md",
    "Models/BoxVertexColors/metadata.json",
    "Models/BoxVertexColors/README.body.md",
    "Models/BoxVertexColors/README.md",
    "Models/BoxVertexColors/glTF-Binary/BoxVertexColors.glb",
    "Models/BoxVertexColors/glTF/BoxVertexColors.gltf",
    "Models/BoxVertexColors/glTF/buffer.bin",
    "Models/VertexColorTest/LICENSE.md",
    "Models/VertexColorTest/metadata.json",
    "Models/VertexColorTest/README.md",
    "Models/VertexColorTest/glTF-Binary/VertexColorTest.glb",
    "Models/Cameras/LICENSE.md",
    "Models/Cameras/metadata.json",
    "Models/Cameras/README.md",
    "Models/Cameras/glTF-Embedded/Cameras.gltf",
    "Models/DirectionalLight/LICENSE.md",
    "Models/DirectionalLight/metadata.json",
    "Models/DirectionalLight/README.md",
    "Models/DirectionalLight/glTF-Binary/DirectionalLight.glb",
    "Models/BoxTextured/LICENSE.md",
    "Models/BoxTextured/metadata.json",
    "Models/BoxTextured/README.body.md",
    "Models/BoxTextured/README.md",
    "Models/BoxTextured/glTF-Binary/BoxTextured.glb",
    "Models/BoxTextured/glTF/BoxTextured.gltf",
    "Models/BoxTextured/glTF/BoxTextured0.bin",
    "Models/BoxTextured/glTF/CesiumLogoFlat.png",
    "Models/MeshPrimitiveModes/LICENSE.md",
    "Models/MeshPrimitiveModes/metadata.json",
    "Models/MeshPrimitiveModes/README.body.md",
    "Models/MeshPrimitiveModes/README.md",
    "Models/MeshPrimitiveModes/glTF/MeshPrimitiveModes.gltf",
    "Models/MeshPrimitiveModes/glTF/buffer.bin",
    "Models/SimpleMeshes/LICENSE.md",
    "Models/SimpleMeshes/metadata.json",
    "Models/SimpleMeshes/README.body.md",
    "Models/SimpleMeshes/README.md",
    "Models/SimpleMeshes/glTF/SimpleMeshes.gltf",
    "Models/SimpleMeshes/glTF/SimpleMeshes.bin",
    "Models/SimpleSparseAccessor/LICENSE.md",
    "Models/SimpleSparseAccessor/metadata.json",
    "Models/SimpleSparseAccessor/README.body.md",
    "Models/SimpleSparseAccessor/README.md",
    "Models/SimpleSparseAccessor/glTF-Embedded/SimpleSparseAccessor.gltf",
    "Models/SimpleSparseAccessor/glTF/SimpleSparseAccessor.bin",
    "Models/SimpleSparseAccessor/glTF/SimpleSparseAccessor.gltf",
    "Models/MultipleScenes/LICENSE.md",
    "Models/MultipleScenes/metadata.json",
    "Models/MultipleScenes/README.body.md",
    "Models/MultipleScenes/README.md",
    "Models/MultipleScenes/glTF/MultipleScenes.gltf",
    "Models/MultipleScenes/glTF/MultipleScenes_triangle.bin",
    "Models/MultipleScenes/glTF/MultipleScenes_square.bin",
    "Models/InterpolationTest/LICENSE.md",
    "Models/InterpolationTest/metadata.json",
    "Models/InterpolationTest/README.body.md",
    "Models/InterpolationTest/README.md",
    "Models/InterpolationTest/glTF-Binary/InterpolationTest.glb",
    "Models/RiggedSimple/LICENSE.md",
    "Models/RiggedSimple/metadata.json",
    "Models/RiggedSimple/README.md",
    "Models/RiggedSimple/glTF-Binary/RiggedSimple.glb",
    "Models/MorphPrimitivesTest/LICENSE.md",
    "Models/MorphPrimitivesTest/metadata.json",
    "Models/MorphPrimitivesTest/README.md",
    "Models/MorphPrimitivesTest/glTF-Binary/MorphPrimitivesTest.glb"
)

foreach ($relativePath in $files) {
    $destination = Join-Path $upstreamRoot $relativePath
    New-Item -ItemType Directory -Force -Path (Split-Path $destination) | Out-Null
    $url = "$rawRoot/$relativePath"
    Write-Host "Fetching $relativePath"
    Invoke-WebRequest -Uri $url -OutFile $destination
}

& (Join-Path $PSScriptRoot "verify-khronos-gltf-corpus.ps1") -FixtureRoot $fixtureRoot
