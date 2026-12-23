# Writes the release body of one version from its CHANGELOG.md section: the section without its
# heading and its links, with each ### heading raised to ##, and a link to the changes since the
# previous version. Fails when CHANGELOG.md has no section for the version.
param([Parameter(Mandatory)] [string] $Version, [string] $Changelog = 'CHANGELOG.md')
$ErrorActionPreference = 'Stop'

$lines = Get-Content -LiteralPath $Changelog -Encoding utf8
$start = [Array]::FindIndex($lines, [Predicate[string]] { param($line) $line -like "## $Version *" })
if ($start -lt 0) { throw "CHANGELOG.md has no section '## $Version'. Add it before you push the tag." }
$end = [Array]::FindIndex($lines, $start + 1, [Predicate[string]] { param($line) $line -like '## *' })
$section = $lines[($start + 1)..($(if ($end -lt 0) { $lines.Count } else { $end }) - 1)]

$changes = foreach ($line in $section) { if ($line -match '^\[Changes\]\((.+)\)$') { $Matches[1] } }
$body = foreach ($line in $section) { if ($line -notmatch '^\[(Release|Changes)\]\(') { $line -replace '^### ', '## ' } }
$text = ($body -join "`n").Trim()
if ($changes) { $text += "`n`n**Full Changelog**: $changes" }
$text
