# Manual upload only: sends one real NuGet multipart PUT and prints its response.
# Protocol: https://github.com/NuGet/NuGet.Client/blob/dev/src/NuGet.Core/NuGet.Protocol/Resources/PackageUpdateResource.cs
# Run with -WhatIf to inspect the package identity without requesting a key or uploading.
[CmdletBinding(SupportsShouldProcess = $true)]
param(
    [string]$PackagePath
)

$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($PackagePath)) {
    $PackagePath = Join-Path (Split-Path -Parent $PSScriptRoot) '.local\community-submit-prep\lingose.0.2.0.nupkg'
}
$endpoint = 'https://push.chocolatey.org/api/v2/package/'
$packageFile = Get-Item -LiteralPath $PackagePath
if ($packageFile.PSIsContainer -or $packageFile.Extension -ne '.nupkg') {
    throw 'PackagePath must identify a .nupkg file.'
}
Write-Host ('Package: {0}' -f $packageFile.FullName)
$hashStream = [System.IO.File]::OpenRead($packageFile.FullName)
try {
    Write-Host ('SHA256: {0}' -f (Get-FileHash -InputStream $hashStream -Algorithm SHA256).Hash)
}
finally {
    $hashStream.Dispose()
}
if (!$PSCmdlet.ShouldProcess($endpoint, 'Upload this package once; a successful request submits it for moderation')) {
    return
}

Add-Type -AssemblyName System.Net.Http
$secureKey = $null
$plainKey = $null
$handler = $null
$client = $null
$request = $null
$multipart = $null
$fileContent = $null
$fileStream = $null
$response = $null
$previousTls = [Net.ServicePointManager]::SecurityProtocol
try {
    $secureKey = Read-Host 'Chocolatey API key (hidden input)' -AsSecureString
    $plainKey = ([System.Net.NetworkCredential]::new('', $secureKey).Password).Trim()
    if ([string]::IsNullOrWhiteSpace($plainKey)) { throw 'API key is empty.' }

    [Net.ServicePointManager]::SecurityProtocol = $previousTls -bor [Net.SecurityProtocolType]::Tls12
    $handler = [System.Net.Http.HttpClientHandler]::new()
    $handler.AllowAutoRedirect = $false
    $client = [System.Net.Http.HttpClient]::new($handler)
    $client.Timeout = [TimeSpan]::FromSeconds(120)
    $request = [System.Net.Http.HttpRequestMessage]::new([System.Net.Http.HttpMethod]::Put, $endpoint)
    $request.Headers.Add('X-NuGet-ApiKey', $plainKey)
    $request.Headers.UserAgent.ParseAdd('Lingose-Manual-Package-Upload/0.2.0')
    $fileStream = [System.IO.File]::OpenRead($packageFile.FullName)
    $fileContent = [System.Net.Http.StreamContent]::new($fileStream)
    $fileContent.Headers.ContentType = [System.Net.Http.Headers.MediaTypeHeaderValue]::new('application/octet-stream')
    $multipart = [System.Net.Http.MultipartFormDataContent]::new()
    $multipart.Add($fileContent, 'package', 'package.nupkg')
    $request.Content = $multipart
    try {
        $response = $client.SendAsync($request).GetAwaiter().GetResult()
    }
    catch {
        $safeError = $_.Exception.Message.Replace($plainKey, '[REDACTED]')
        throw "No confirmed upload result: $safeError Check your account before any further upload."
    }
    $body = $response.Content.ReadAsStringAsync().GetAwaiter().GetResult()
    $safeBody = $body.Replace($plainKey, '[REDACTED]')
    Write-Host ('HTTP {0} {1}' -f [int]$response.StatusCode, $response.ReasonPhrase)
    if ([string]::IsNullOrWhiteSpace($safeBody)) {
        Write-Output '(Response body is empty.)'
    }
    else {
        Write-Output $safeBody
    }
    if (!$response.IsSuccessStatusCode) {
        throw ('Upload returned HTTP {0}; inspect the response above. No automatic retry was made.' -f [int]$response.StatusCode)
    }
    Write-Host 'The server accepted this request. Check the package status in your account; do not push it again.'
}
finally {
    if ($response) { $response.Dispose() }
    if ($request) { $request.Dispose() }
    if ($multipart) { $multipart.Dispose() }
    if ($fileContent) { $fileContent.Dispose() }
    if ($fileStream) { $fileStream.Dispose() }
    if ($client) { $client.Dispose() }
    if ($handler) { $handler.Dispose() }
    if ($secureKey) { $secureKey.Dispose() }
    Remove-Variable plainKey, secureKey -ErrorAction SilentlyContinue
    [Net.ServicePointManager]::SecurityProtocol = $previousTls
}
