param(
    [string]$Image = "ghcr.io/tooncoderstis/prestasi-inovasi-personal",
    [string]$Tag = "latest",
    [switch]$Push,
    [switch]$AlsoLatest
)

# Build image DI PC LOKAL (linux/amd64) lalu push ke GHCR.
# EasyPanel hanya pull image - JANGAN build di server.
# Catatan: jangan pakai $ErrorActionPreference="Stop" karena Docker menulis progres ke stderr
# dan PowerShell 5.1 menganggapnya error; kegagalan tetap ditangani lewat cek $LASTEXITCODE.
$ErrorActionPreference = "Continue"
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    $full = "${Image}:${Tag}"
    $repoUrl = "https://github.com/tooncoderstis/prestasi-inovasi-personal"

    Write-Host "==> Building $full (linux/amd64)" -ForegroundColor Cyan
    docker build `
        --platform linux/amd64 `
        -f Dockerfile `
        --build-arg "APP_VERSION=$Tag" `
        --label "org.opencontainers.image.source=$repoUrl" `
        --label "org.opencontainers.image.version=$Tag" `
        -t $full `
        .
    if ($LASTEXITCODE -ne 0) { throw "Build gagal." }

    if ($AlsoLatest -and $Tag -ne "latest") {
        docker tag $full "${Image}:latest"
    }

    if ($Push) {
        Write-Host "==> Pushing $full" -ForegroundColor Cyan
        docker push $full
        if ($LASTEXITCODE -ne 0) { throw "Push gagal." }

        if ($AlsoLatest -and $Tag -ne "latest") {
            Write-Host "==> Pushing ${Image}:latest" -ForegroundColor Cyan
            docker push "${Image}:latest"
            if ($LASTEXITCODE -ne 0) { throw "Push latest gagal." }
        }
    }

    Write-Host "==> Selesai: $full" -ForegroundColor Green
}
finally {
    Pop-Location
}
