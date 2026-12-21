$ErrorActionPreference='Continue'
$base=Join-Path $env:USERPROFILE 'stellar-viability-dec20'
$d=Join-Path $env:USERPROFILE 'allocra-testnet-demo'
$cli=Join-Path $base 'stellar.exe'
$cfg=Join-Path $base 'config'
$router='CBDM2YZLBUKWVBIBT655TB2FB3ZAVN4MT6YP5MI4QAXMOC6UPYMKX6SF'
$asset='CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC'
$permanent='GC4ZGLOS44GEN2KS3XMBOP7DMK6VYNKUPBWGXGF53ETQK4D37YSNUVW7'
$aliases=@('lab-a','lab-b','lab-c')
$owners=@($aliases|ForEach-Object {(& $cli --config-dir $cfg keys address $_).Trim()})
$vendor=(& $cli --config-dir $cfg keys address lab-vendor).Trim()
if((@($owners + $vendor | Select-Object -Unique)).Count -ne 4 -or ($owners+$vendor) -contains $permanent){throw 'Unsafe participant configuration'}
$statePath=Join-Path $d 'evidence.json'
$state=@{router=$router;asset=$asset;owners=$owners;vendor=$vendor;nonce='2026122101';reference='c3'+('21'*31);doc=('ab'*32);steps=@{}}
if(Test-Path $statePath){$old=Get-Content $statePath -Raw|ConvertFrom-Json; foreach($p in $old.PSObject.Properties){if($p.Name -ne 'steps'){$state[$p.Name]=$p.Value}};foreach($p in $old.steps.PSObject.Properties){$state.steps[$p.Name]=$p.Value}}
function Save-State {$state|ConvertTo-Json -Depth 20|Set-Content -Encoding ascii $statePath}
function Run([string]$name,[string]$id,[string]$actor,[string]$send,[string[]]$argv,[bool]$reject=$false){
  if($send -eq 'yes' -and $state.steps.ContainsKey($name)){return $state.steps[$name].result}
  [Console]::WriteLine("STEP $name")
  $log=Join-Path $d ($name+'.log')
  $out=@(& $cli --config-dir $cfg contract invoke --id $id --source $actor --network testnet "--send=$send" -- @argv 2>&1 | ForEach-Object {"$_"})
  $code=$LASTEXITCODE
  $out|Set-Content -Encoding utf8 $log
  if($reject){if($code -eq 0){throw "Expected failure: $name"}; [Console]::WriteLine("REJECTED: "+(($out -join ' ').Substring(0,[Math]::Min(600,($out -join ' ').Length)))); $state.steps[$name]=@{error=($out -join [Environment]::NewLine);exit=$code};Save-State;return}
  if($code -ne 0){throw ("FAIL $name : "+($out -join [Environment]::NewLine))}
  $result=($out|Where-Object {$_ -match '^(".*"|\{.*\}|\[.*\]|null|[0-9]+|C[A-Z2-7]{55})$'}|Select-Object -Last 1)
  $tx=[regex]::Match(($out -join [Environment]::NewLine),'(?i)(?:/tx/|transaction hash(?: is)?[: ]+)([a-f0-9]{64})').Groups[1].Value
  $state.steps[$name]=@{result=$result;tx=$tx;exit=$code};Save-State
  [Console]::WriteLine("OK $name $result $tx")
  return $result
}
function Read-Value([string]$name,[string]$id,[string[]]$argv){Run $name $id 'lab-a' 'no' $argv}
function Balances([string]$label){
  $v=@(); foreach($addr in ($vaults+$vendor)){$i=$v.Count;$v+=[long]((Read-Value "$label-$i" $asset @('balance','--id',$addr)) -replace '"','')}
  [Console]::WriteLine("BALANCES $label : "+($v -join ','));$state[$label]=$v;Save-State;return ,$v
}
$vaults=@()
for($i=0;$i -lt 3;$i++){
  $v=Run "create-$i" $router $aliases[$i] 'yes' @('create_vault','--owner',$owners[$i],'--nonce',$state.nonce,'--vendor',$vendor,'--category','1','--cap','100000000')
  $v=$v.Trim('"');if($v -notmatch '^C[A-Z2-7]{55}$'){throw "Invalid vault output $v"};$vaults+=$v
}
$state.vaults=$vaults;Save-State
for($i=0;$i -lt 3;$i++){$null=Run "fund-$i" $asset $aliases[$i] 'yes' @('transfer','--from',$owners[$i],'--to',$vaults[$i],'--amount','100000000')}
$amounts=@('50000000','30000000','20000000')
$invoice=@{vendor=$vendor;reference=$state.reference;version=1;doc=$state.doc;category=1;total='100000000';allocations=@(for($i=0;$i -lt 3;$i++){@{vault=$vaults[$i];amount=$amounts[$i]}})}
$invoiceFile=Join-Path $d 'invoice.json'
$invoice|ConvertTo-Json -Depth 6 -Compress|Set-Content -Encoding ascii $invoiceFile
$digest=(Run 'publish' $router 'lab-vendor' 'yes' @('publish','--i-file-path',$invoiceFile)).Trim('"')
if($digest -notmatch '^[a-fA-F0-9]{64}$'){throw "Bad digest $digest"}
$state.digest=$digest;Save-State
$expiry=[DateTimeOffset]::UtcNow.AddHours(12).ToUnixTimeSeconds().ToString()
$settle=@('settle','--vendor',$vendor,'--reference',$state.reference)
$record=@('get_record','--vendor',$vendor,'--reference',$state.reference)
for($i=0;$i -lt 2;$i++){$null=Run "approve-$i" $vaults[$i] $aliases[$i] 'yes' @('approve','--digest',$digest,'--amount',$amounts[$i],'--expiry',$expiry)}
if(!$state.steps.ContainsKey('settle')){
  $before=Balances 'before'
  $null=Read-Value 'record-open' $router $record
  $null=Run 'missing-approval' $router 'lab-a' 'no' $settle $true
  $failed=Balances 'after-rejection'
  if(($before -join ',') -ne ($failed -join ',')){throw 'Rejected settlement changed balances'}
  $null=Run 'approve-2' $vaults[2] 'lab-c' 'yes' @('approve','--digest',$digest,'--amount',$amounts[2],'--expiry',$expiry)
  $null=Run 'settle' $router 'lab-a' 'yes' $settle
}
$before=$state.before
$after=Balances 'after-settlement'
if($after[0] -ne 50000000 -or $after[1] -ne 70000000 -or $after[2] -ne 80000000 -or ($after[3]-$before[3]) -ne 100000000){throw 'Settlement balance discrepancy'}
$null=Read-Value 'record-settled' $router $record
$null=Run 'replay' $router 'lab-a' 'no' $settle $true
$replay=Balances 'after-replay'
if(($replay -join ',') -ne ($after -join ',')){throw 'Replay changed balances'}
$state.passed=$true;Save-State
[Console]::WriteLine('PUBLIC TESTNET VALIDATION PASSED')
