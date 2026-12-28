# CLAUDE 28-12-26 :: reads text aloud with the voice built into Windows.
# The text arrives on standard input, so quotes in it cannot break the command.
Add-Type -AssemblyName System.Speech
$voice = New-Object System.Speech.Synthesis.SpeechSynthesizer
$voice.Rate = 1
$voice.Speak([Console]::In.ReadToEnd())
