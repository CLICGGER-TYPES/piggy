param([int]$ParentId, [string]$Install, [string]$Stage, [string]$Backup)
$ErrorActionPreference = 'Stop'
$items = @(__MANAGED_ITEMS__)
$undo = New-Object System.Collections.Stack
$exe = Join-Path $Install 'piggy.exe'

function Move-Managed([string]$FromPath, [string]$ToPath) {
    if (Test-Path -LiteralPath $ToPath) { throw "Already exists: $ToPath" }
    Move-Item -LiteralPath $FromPath -Destination $ToPath
    $undo.Push(@{From=$ToPath; To=$FromPath})
}

try {
    $parent = Get-Process -Id $ParentId -ErrorAction SilentlyContinue
    if ($parent -and !$parent.WaitForExit(15000)) { return }
    $created = $false
    try {
        if (Test-Path -LiteralPath $Backup) { throw 'Previous backup exists' }
        [IO.Directory]::CreateDirectory($Backup) | Out-Null
        $created = $true
        foreach ($item in $items) {
            $source = Join-Path $Stage $item
            if (!(Test-Path -LiteralPath $source)) { continue }
            $dest = Join-Path $Install $item
            if (Test-Path -LiteralPath $dest) {
                Move-Managed $dest (Join-Path $Backup $item)
            }
            Move-Managed $source $dest
        }
        Start-Process -FilePath $exe -WorkingDirectory $Install
    } catch {
        $restored = $true
        while ($undo.Count) {
            $move = $undo.Pop()
            try { Move-Item -LiteralPath $move.From -Destination $move.To }
            catch { $restored = $false }
        }
        if ($created -and $restored) { [IO.Directory]::Delete($Backup) }
        Start-Process -FilePath $exe -WorkingDirectory $Install
        return
    }
    Remove-Item -LiteralPath $Backup -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $Stage -Recurse -Force -ErrorAction SilentlyContinue
} finally {
    Remove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue
}
