$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
Write-Host "Building Chronix release executable and Windows installer (.exe)..." -ForegroundColor Red
npm run tauri build
