# MoonTerm Shell Integration for PowerShell (pwsh and Windows PowerShell)
# MoonTerm loads this automatically for PowerShell sessions it starts while shell
# integration is enabled. It can also be dot-sourced from your $PROFILE.
# It enables OSC 133 shell integration for command lifecycle tracking and
# reports the working directory with OSC 9;9.
# MoonTerm passes this file inline to -Command, so it uses no double quotes.

if ($env:MOONTERM_SHELL_INTEGRATION -eq '1' -and -not $global:__MoonTermShellIntegrationLoaded) {
    $global:__MoonTermShellIntegrationLoaded = $true
    $global:__MoonTermPromptInitialized = $false
    # Wrap the prompt the profile defined (oh-my-posh, starship, ...).
    $global:__MoonTermOriginalPrompt = $function:prompt

    # OSC 133 markers:
    # A = Prompt start (shell is displaying prompt)
    # B = Command input start (user is typing)
    # C = Command executing
    # D;code = Command finished with exit code
    function global:prompt {
        # Read the previous command's status before anything resets it.
        $moontermSucceeded = $global:?
        $moontermExitCode = $global:LASTEXITCODE
        $esc = [char]27
        $st = [string]$esc + '\'
        $markers = ''
        # Only emit D after the first prompt (not on shell startup)
        if ($global:__MoonTermPromptInitialized) {
            $code = 0
            if (-not $moontermSucceeded) {
                $code = 1
                if ($moontermExitCode) { $code = $moontermExitCode }
            }
            $markers += [string]$esc + ']133;D;' + $code + $st
        }
        $global:__MoonTermPromptInitialized = $true

        $location = $executionContext.SessionState.Path.CurrentLocation
        if ($location.Provider.Name -eq 'FileSystem') {
            $markers += [string]$esc + ']9;9;' + $location.ProviderPath + $st
        }
        $markers += [string]$esc + ']133;A' + $st

        $originalPrompt = $global:__MoonTermOriginalPrompt
        if (-not $originalPrompt) {
            $originalPrompt = { 'PS ' + $executionContext.SessionState.Path.CurrentLocation + '> ' }
        }
        # Give the original prompt the status it would have seen: $? is
        # false again right after a failed statement.
        $global:LASTEXITCODE = $moontermExitCode
        if (-not $moontermSucceeded) { Write-Error 'moonterm' -ErrorAction Ignore }
        $original = -join $originalPrompt.Invoke()
        $global:LASTEXITCODE = $moontermExitCode

        $prefix = $env:MOONTERM_TAB_TITLE_PREFIX
        if ($prefix -and $location.Provider.Name -eq 'FileSystem') {
            $markers += [string]$esc + ']2;' + $prefix + 'prompt:' + $location.ProviderPath + $st
        }

        $markers + $original + [string]$esc + ']133;B' + $st
    }

    # PSReadLine reads the line through this function; once it has one, the
    # command starts. The call to it comes first: it looks at $? itself.
    if ($function:PSConsoleHostReadLine) {
        $global:__MoonTermOriginalReadLine = $function:PSConsoleHostReadLine
        function global:PSConsoleHostReadLine {
            $line = & $global:__MoonTermOriginalReadLine
            $text = ([string]$line -replace '[\x00-\x1f\x7f-\x9f]+', ' ').Trim()
            if ($text) {
                $esc = [char]27
                $st = [string]$esc + '\'
                $start = ''
                if ($env:MOONTERM_TAB_TITLE_PREFIX) {
                    $start = [string]$esc + ']2;' + $env:MOONTERM_TAB_TITLE_PREFIX + 'command:' + $text.Substring(0, [Math]::Min(300, $text.Length)) + $st
                }
                [Console]::Write($start + [string]$esc + ']133;C' + $st)
            }
            $line
        }
    }
}
