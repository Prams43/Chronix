$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
Write-Host "Starting Chronix (Rust + Tauri v2) in dev mode..." -ForegroundColor Red
npm run tauri dev
