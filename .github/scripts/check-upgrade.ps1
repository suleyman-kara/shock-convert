# Run only on a clean GitHub-hosted Windows runner.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Only run this test on a hosted Actions runner.'
}
$install = Join-Path $env:LOCALAPPDATA 'Programs\ShockConvert'
$arp = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{6F1B7C52-3D0A-4E8B-9A57-5C0D2E94B1A3}_is1'
$associations = 'HKCU:\Software\Classes\SystemFileAssociations'
$pdf = "$associations\.pdf\shell\ShockConvert"
$png = "$associations\.png\shell\ShockConvert"
if ((Test-Path $install) -or (Test-Path $arp) -or (Test-Path $png) -or (Test-Path $pdf)) {
    throw 'Expected a clean runner'
}

function Install-ShockTestPackage([string]$Path, [string]$Version) {
    $process = Start-Process -FilePath $Path -ArgumentList '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-' -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "Setup failed with exit code $($process.ExitCode)" }
    if ((Get-ItemProperty -LiteralPath $arp).DisplayVersion -ne $Version) { throw 'Unexpected installed version' }
    if (-not (Test-Path -LiteralPath $png)) { throw 'Missing PNG menu' }
}

$env:SHOCK_CONVERT_CONFIG_DIR = Join-Path $env:RUNNER_TEMP 'upgrade-config'
$old = Join-Path $env:RUNNER_TEMP 'previous.exe'
Invoke-WebRequest 'https://github.com/suleyman-kara/shock-convert/releases/download/v0.2.0/shock-convert-setup-0.2.0.exe' -OutFile $old
if ((Get-FileHash $old).Hash -ne '6B85D0D3BD2882442490E36319692244E7E16FA7CE12D379323C5DF216E91461') {
    throw 'Unexpected v0.2.0 installer hash'
}
Install-ShockTestPackage $old '0.2.0'
New-Item -ItemType Directory -Force -Path $env:SHOCK_CONVERT_CONFIG_DIR | Out-Null
$preset = Join-Path $env:SHOCK_CONVERT_CONFIG_DIR 'presets.toml'
Set-Content -LiteralPath $preset -Value '# Preserved user preferences'
$before = (Get-FileHash $preset).Hash
Install-ShockTestPackage ".\dist\shock-convert-setup-$env:VERSION.exe" $env:VERSION
if ((Get-FileHash $preset).Hash -ne $before) { throw 'Preferences changed' }
$cmd = (Get-Item -LiteralPath "$pdf\shell\zy-combine\command").GetValue('')
if ($cmd -ne ('"' + $install + '\shock-convert.exe" shell-combine "%1"')) { throw "Unexpected PDF command $cmd" }
if ((Get-FileHash "$install\shock-convert.exe").Hash -ne (Get-FileHash 'target/release/shock-convert.exe').Hash) {
    throw 'Upgrade did not install the new executable'
}
Write-Host "Verified 0.2.0 -> $env:VERSION, product code, executable, settings, PNG and PDF menus."
