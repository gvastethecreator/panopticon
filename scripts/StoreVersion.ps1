#Requires -Version 5.1

# Partner Center rejects package versions whose first part is 0 and reserves the
# fourth part, so the MSIX major is the Cargo major plus one. The offset keeps
# versions increasing across every future Cargo release, including 1.0.0.
function ConvertTo-MsixVersion {
    param([Parameter(Mandatory)] [string] $CargoVersion)

    if ($CargoVersion -notmatch '^(?<major>\d+)\.(?<minor>\d+)\.(?<patch>\d+)$') {
        throw "Cargo version must be major.minor.patch for Store packaging: $CargoVersion"
    }
    $parts = @(([long] $Matches.major + 1), [long] $Matches.minor, [long] $Matches.patch)
    foreach ($part in $parts) {
        if ($part -gt 65535) {
            throw "MSIX version parts must not exceed 65535: $CargoVersion"
        }
    }
    return "$($parts -join '.').0"
}

function Get-CargoPackageVersion {
    param([Parameter(Mandatory)] [string] $CargoTomlPath)

    $cargoText = Get-Content -LiteralPath $CargoTomlPath -Raw
    if ($cargoText -notmatch '(?m)^version\s*=\s*"(?<version>\d+\.\d+\.\d+)"') {
        throw "Could not parse the package version from $CargoTomlPath."
    }
    return $Matches.version
}
