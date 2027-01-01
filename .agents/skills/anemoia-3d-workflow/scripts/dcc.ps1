#requires -Version 7.3
# Read-only. Pair this host's loopback Chrome socket with a Blender Local Control PID.
[CmdletBinding()]
param(
    [int]$BlenderPid,
    [string]$Before,
    [string]$OutFile
)
$ErrorActionPreference = 'Stop'
$client = Join-Path $env:LOCALAPPDATA 'BlenderControl\mcp\client.mjs'
if (!(Test-Path -LiteralPath $client -PathType Leaf)) {throw "Local control client missing. Use the two bridge UIs and inspect the imported scene manually."}
if ($OutFile -and (Test-Path -LiteralPath $OutFile)) {throw 'Choose a new snapshot path.'}
function Read-BlenderState([string]$Operation, [hashtable]$Options) {
    $payload = ConvertTo-Json -InputObject $Options -Compress
    $reply = & node.exe $client $Operation $payload
    if ($LASTEXITCODE -ne 0) {throw "Blender read failed ($Operation). Wait for the UI to settle and inspect before sending anything."}
    return ($reply | ConvertFrom-Json -AsHashtable)
}
$previous = if ($Before) {Get-Content -LiteralPath $Before -Raw | ConvertFrom-Json -AsHashtable}
if ($Before -and $previous.schema -ne 'anemoia.dcc.1') {throw 'This is not a DCC snapshot.'}
if ($Before -and !$BlenderPid) {$BlenderPid = $previous.pid}
$instances = Read-BlenderState 'list_instances' @{}
$paired = @(foreach ($id in $instances.pids) {
    if ($BlenderPid -and $id -ne $BlenderPid) {continue}
    $app = Get-Process -Id $id -ErrorAction SilentlyContinue
    if (!$app -or $app.ProcessName -ne 'blender') {continue}
    $conns = Get-NetTCPConnection -OwningProcess $id -LocalAddress 127.0.0.1 -LocalPort 60600 -State Established -ErrorAction SilentlyContinue
    foreach ($c in $conns) {
        $peers = Get-NetTCPConnection -LocalAddress 127.0.0.1 -LocalPort $c.RemotePort -RemoteAddress 127.0.0.1 -RemotePort 60600 -State Established -ErrorAction SilentlyContinue
        $chrome = $peers | Where-Object {(Get-Process -Id $_.OwningProcess -ErrorAction SilentlyContinue).ProcessName -eq 'chrome'}
        if ($chrome) {$app; break}
    }
})
if (!$paired.Count) {throw 'No matching Chrome and Blender connection on 127.0.0.1:60600. Inspect Studio DCC Bridge and the Tripo sidebar. Do not resend.'}
if ($paired.Count -ne 1) {throw "Choose -BlenderPid from $($paired.Id -join ', ')."}
$target = $paired[0]
$start = $target.StartTime.ToUniversalTime().Ticks.ToString()
$scene = Read-BlenderState 'get_scene_info' @{pid=$target.Id; limit=100}
if ($scene.pid -ne $target.Id) {throw 'Unexpected scene process.'}
if ($Before -and ($previous.pid -ne $target.Id -or $previous.started -ne $start -or
                  $previous.scene -cne $scene.scene -or $previous.file -cne $scene.file)) {
    throw 'The process, scene or file changed. Establish the right target before comparing.'
}
$objects = @($scene.objects)
while ($objects.Count -lt $scene.object_count) {
    $page = Read-BlenderState 'get_scene_info' @{pid=$target.Id; limit=100; offset=$objects.Count}
    if (!$page.objects.Count -or $page.object_count -ne $scene.object_count -or $page.scene -cne $scene.scene) {
        throw 'Scene changed while reading. Wait for a stable import and inspect again.'
    }
    $objects += $page.objects
}
$names = @($objects | ForEach-Object {$_['name']})
if ($names.Count -ne $scene.object_count) {throw 'Incomplete object list.'}
$result = [ordered]@{
    schema='anemoia.dcc.1'; utc=[DateTime]::UtcNow.ToString('o'); pid=$target.Id; started=$start
    blender=$scene.blender; control=$scene.control; scene=$scene.scene; file=$scene.file
    modified=$scene.modified; meshes=$scene.mesh_count; vertices=$scene.vertices; polygons=$scene.polygons
    materials=$scene.materials; images=$scene.images; names=$names; chromePeer=$true
}
if ($Before) {
    $added = @($objects | Where-Object {$_['name'] -cnotin $previous.names -and $_['type'] -eq 'MESH' -and $_['polygons'] -gt 0})
    $result.addedMeshes = $added
    $result.removedNames = @($previous.names | Where-Object {$_ -cnotin $names})
    $result.faceDelta = $scene.polygons - $previous.polygons
    $result.imageDelta = $scene.images - $previous.images
    $result.materialDelta = $scene.materials - $previous.materials
    if (!$added.Count -or $result.faceDelta -le 0 -or $result.removedNames.Count) {
        throw 'No unambiguous additive mesh import. Check the Studio job, Blender log and scene. Do not resend automatically.'
    }
}
$json = $result | ConvertTo-Json -Depth 8
if ($OutFile) {
    $path = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutFile)
    [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($path)) | Out-Null
    $stream = [IO.File]::Open($path, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write)
    try {$stream.Write([Text.Encoding]::UTF8.GetBytes($json + [Environment]::NewLine))}
    finally {$stream.Dispose()}
}
$json
