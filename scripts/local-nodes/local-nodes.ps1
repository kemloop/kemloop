<#
.SYNOPSIS
  Runs Kemloop mailbox nodes on this computer for phones on the same Wi-Fi.

.DESCRIPTION
  Starts the nodes on the computer's local network address, shows what they do
  as it happens, and serves a page from which a phone downloads the test app
  and copies the node addresses. See docs/local-test.md.

  Written for Windows PowerShell 5.1; also runs in PowerShell 7. Keep this file
  in ASCII: PowerShell 5.1 misreads UTF-8 without a byte order mark.
#>
param(
    # The mailbox node program. Default: next to this script, or a local build.
    [string]$NodeExe,
    # How many nodes to run. Automatic delivery keeps keys on 3 nodes.
    [ValidateRange(1, 9)][int]$Nodes = 3,
    # This computer's address on the Wi-Fi. Default: found automatically.
    [string]$Address,
    # Node i listens on UDP port BasePort + i.
    [int]$BasePort = 4100,
    # TCP port of the page for the phones.
    [int]$PagePort = 8080,
    # Where the nodes keep their keys, stored fragments and logs.
    [string]$DataDir = (Join-Path $PSScriptRoot 'data'),
    # Do not add the Windows firewall rules.
    [switch]$NoFirewall,
    # Remove the Windows firewall rules and exit.
    [switch]$RemoveFirewall
)
$ErrorActionPreference = 'Stop'
$RuleName = 'Kemloop local nodes'

# Runs a command in a new window with administrator rights (Windows asks).
function Invoke-Elevated([string]$Command) {
    $encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($Command))
    Start-Process powershell -Verb RunAs -Wait -WindowStyle Hidden `
        -ArgumentList "-NoProfile -EncodedCommand $encoded"
}

if ($RemoveFirewall) {
    Invoke-Elevated "Remove-NetFirewallRule -DisplayName '$RuleName'"
    Write-Host 'Firewall rules removed.'
    exit 0
}

if (-not $NodeExe) {
    $candidates = @(
        (Join-Path $PSScriptRoot 'kemloop-mailbox.exe'),
        (Join-Path $PSScriptRoot '..\..\target\release\kemloop-mailbox.exe')
    )
    $NodeExe = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $NodeExe) {
        throw 'kemloop-mailbox.exe not found. Extract the whole ZIP file first, or build it with: cargo build --release -p mailbox-node'
    }
}
$NodeExe = (Resolve-Path $NodeExe).Path

if (-not $Address) {
    # The connected adapter that has a gateway (the router), best route first.
    $route = Get-NetRoute -DestinationPrefix '0.0.0.0/0' -ErrorAction SilentlyContinue |
        Where-Object { $_.NextHop -ne '0.0.0.0' } |
        Sort-Object { $_.RouteMetric + $_.InterfaceMetric } | Select-Object -First 1
    if ($route) {
        $Address = Get-NetIPAddress -InterfaceIndex $route.InterfaceIndex -AddressFamily IPv4 |
            Select-Object -First 1 -ExpandProperty IPAddress
    }
    if (-not $Address) { throw 'No local network found. Connect to the Wi-Fi, or pass -Address.' }
}

if (-not $NoFirewall) {
    # Phones reach the nodes only if the firewall lets them in. The rules admit
    # nothing from outside the local network.
    $rules = @(Get-NetFirewallRule -DisplayName $RuleName -ErrorAction SilentlyContinue)
    $programs = @($rules | Get-NetFirewallApplicationFilter | ForEach-Object { $_.Program })
    $ports = @($rules | Get-NetFirewallPortFilter | ForEach-Object { $_.LocalPort })
    if ($programs -notcontains $NodeExe -or $ports -notcontains "$PagePort") {
        Write-Host 'Windows will ask for permission to let phones on this Wi-Fi reach the nodes. Answer Yes.'
        $exe = $NodeExe.Replace("'", "''")
        Invoke-Elevated @"
Remove-NetFirewallRule -DisplayName '$RuleName' -ErrorAction SilentlyContinue
New-NetFirewallRule -DisplayName '$RuleName' -Direction Inbound -Action Allow -Protocol UDP -Program '$exe' -RemoteAddress LocalSubnet
New-NetFirewallRule -DisplayName '$RuleName' -Direction Inbound -Action Allow -Protocol TCP -LocalPort $PagePort -RemoteAddress LocalSubnet
"@
        if (-not (Get-NetFirewallRule -DisplayName $RuleName -ErrorAction SilentlyContinue)) {
            Write-Warning 'The firewall rules were not added: phones may not be able to connect.'
        }
    }
}

# --- Nodes -----------------------------------------------------------------

$running = @()
$addresses = @()

# Prints what each node logged since the last call.
function Show-Logs {
    foreach ($n in $script:running) {
        $line = $n.Reader.ReadLine()
        while ($null -ne $line) {
            # A log line starts with its UTC time; show the local time instead.
            if ($line -match '^(\d{4}-\S+Z)\s+(.*)$') {
                $time = [DateTimeOffset]::Parse($Matches[1], [Globalization.CultureInfo]::InvariantCulture)
                $text = $Matches[2] -replace 'mailbox_node::node: ', ''
                Write-Host ('{0} [node {1}] {2}' -f $time.ToLocalTime().ToString('HH:mm:ss'), $n.Number, $text)
            }
            $line = $n.Reader.ReadLine()
        }
    }
}

function Start-Node([int]$Number, [string]$Bootstrap) {
    $dir = Join-Path $DataDir "node$Number"
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $log = Join-Path $dir 'node.log'
    $errors = Join-Path $dir 'node.err'
    $arguments = "--data-dir `"$dir`" --listen /ip4/$Address/udp/$($BasePort + $Number)/quic-v1"
    if ($Bootstrap) { $arguments += " --bootstrap $Bootstrap" }
    $process = Start-Process $NodeExe -ArgumentList $arguments -NoNewWindow -PassThru `
        -RedirectStandardOutput $log -RedirectStandardError $errors
    $null = $process.Handle # keeps ExitCode readable in PowerShell 5.1
    $stream = New-Object IO.FileStream($log, 'OpenOrCreate', 'Read', 'ReadWrite')
    $node = @{ Number = $Number; Process = $process; Reader = (New-Object IO.StreamReader($stream)) }
    $script:running += $node
    foreach ($i in 1..100) {
        # The node prints its address on a line of its own once it listens.
        $found = Select-String -Path $log -Pattern '^/ip4/\S+/p2p/\S+$' | Select-Object -First 1
        if ($found) { return $found.Line }
        if ($process.HasExited) { break }
        Start-Sleep -Milliseconds 100
    }
    throw "Node $Number did not start: $(Get-Content $errors -Raw)"
}

# --- Page for the phones ---------------------------------------------------

function Send-Response($Stream, [string]$Status, [string]$Type, [IO.Stream]$Body, [string]$Extra) {
    $head = "HTTP/1.1 $Status`r`nContent-Type: $Type`r`nContent-Length: $($Body.Length)`r`n" +
        "Cache-Control: no-store`r`n${Extra}Connection: close`r`n`r`n"
    $bytes = [Text.Encoding]::ASCII.GetBytes($head)
    $Stream.Write($bytes, 0, $bytes.Length)
    $buffer = New-Object byte[] 262144
    while (($read = $Body.Read($buffer, 0, $buffer.Length)) -gt 0) {
        $Stream.Write($buffer, 0, $read)
        Show-Logs
    }
}

function Get-Apk {
    Get-ChildItem -Path $PSScriptRoot -Filter '*.apk' | Sort-Object LastWriteTime | Select-Object -Last 1
}

# Answers one browser request. Only these two paths exist.
function Receive-Request($Client) {
    $Client.ReceiveTimeout = 2000
    $Client.SendTimeout = 20000
    $stream = $Client.GetStream()
    $reader = New-Object IO.StreamReader($stream, [Text.Encoding]::ASCII)
    $request = $reader.ReadLine()
    while ($reader.ReadLine()) { }
    $apk = Get-Apk
    if ($request -match '^GET /kemloop\.apk[ ?]' -and $apk) {
        Write-Host "A phone is downloading $($apk.Name)"
        $body = [IO.File]::OpenRead($apk.FullName)
        $type = 'application/vnd.android.package-archive'
        $status = '200 OK'
        $extra = "Content-Disposition: attachment; filename=`"kemloop.apk`"`r`n"
    } else {
        $type = 'text/html; charset=utf-8'
        $extra = ''
        if ($request -match '^GET /[ ?]') {
            $status = '200 OK'
            $html = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'page.html'), [Text.Encoding]::UTF8)
            $html = $html.Replace('{{NODES}}', ($addresses -join "`n"))
            $html = $html.Replace('{{APK}}', $(if ($apk) { 'yes' } else { 'no' }))
        } else {
            $status = '404 Not Found'
            $html = 'Not found'
        }
        $body = New-Object IO.MemoryStream(, [Text.Encoding]::UTF8.GetBytes($html))
    }
    try { Send-Response $stream $status $type $body $extra } finally { $body.Dispose() }
}

# --- Run -------------------------------------------------------------------

$listener = $null
try {
    # What each node does, without contents or accounts; no color codes in files.
    $env:RUST_LOG = 'warn,mailbox_node=debug'
    $env:NO_COLOR = '1'
    foreach ($i in 1..$Nodes) {
        $first = if ($addresses.Count) { $addresses[0] } else { '' }
        $addresses += Start-Node $i $first
    }
    $listener = New-Object Net.Sockets.TcpListener([Net.IPAddress]::Parse($Address), $PagePort)
    $listener.Start()

    Write-Host ''
    Write-Host "$Nodes nodes running. On each phone, on this same Wi-Fi, open:"
    Write-Host ''
    Write-Host "    http://${Address}:$PagePort" -ForegroundColor Green
    Write-Host ''
    if (-not (Get-Apk)) { Write-Host 'No .apk file next to this script: the page will not offer the app.' }
    Write-Host 'Node addresses, for Settings > Network in the app:'
    $addresses | ForEach-Object { Write-Host $_ }
    Write-Host ''
    Write-Host 'Keep this window open. Ctrl+C stops the nodes. What they do appears below.'
    Write-Host ''

    while ($true) {
        Show-Logs
        foreach ($n in $running) {
            if ($n.Process.HasExited) { throw "Node $($n.Number) stopped (exit code $($n.Process.ExitCode))." }
        }
        if ($listener.Pending()) {
            $client = $listener.AcceptTcpClient()
            # A browser that opens a connection and leaves is not a problem.
            try { Receive-Request $client } catch [IO.IOException] { } catch {
                Write-Host "Page request failed: $($_.Exception.Message)"
            } finally { $client.Close() }
        } else {
            Start-Sleep -Milliseconds 200
        }
    }
} finally {
    if ($listener) { $listener.Stop() }
    foreach ($n in $running) {
        if (-not $n.Process.HasExited) { Stop-Process -InputObject $n.Process -ErrorAction SilentlyContinue }
        $n.Reader.Dispose()
    }
}
