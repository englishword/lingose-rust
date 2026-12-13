$ErrorActionPreference = 'Stop'

if (Get-OSArchitectureWidth -Compare 32) {
    throw 'Lingose 1.0.0 provides a Windows x64 executable only.'
}
if ($env:chocolateyForceX86 -eq 'true') {
    throw 'Lingose 1.0.0 does not provide an x86 executable.'
}

$packageArgs = @{
    PackageName    = 'lingose'
    UnzipLocation  = $PSScriptRoot
    Url64bit       = 'https://github.com/englishword/lingose-rust/releases/download/v1.0.0/lingose-v1.0.0-windows-x86_64.zip'
    Checksum64     = 'b5690f7cda12f424189626d90d0592341edceeafa33c0f7e621231908f6f651b'
    ChecksumType64 = 'sha256'
}
Install-ChocolateyZipPackage @packageArgs
# Chocolatey automatically creates/removes the shim for the downloaded .exe.
# Preserve the full archive, including the project and third-party notices.
