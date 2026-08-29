$ErrorActionPreference = "Stop"

git config core.hooksPath .githooks
Write-Host "Magpie Git hooks enabled for this checkout."
