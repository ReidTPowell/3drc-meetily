param(
    [Parameter(Mandatory=$true)][string]$Ffmpeg,
    [Parameter(Mandatory=$true)][string]$OutputDirectory
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Path $OutputDirectory -Force | Out-Null
Add-Type -AssemblyName System.Speech
$speech = New-Object System.Speech.Synthesis.SpeechSynthesizer
try {
    $speech.SetOutputToWaveFile((Join-Path $OutputDirectory 'synthetic-speech.wav'))
    $speech.Speak('This is a synthetic scientific review. The pilot cohort contains forty two samples. We agreed to validate the assay with blinded controls. Maya will prepare the validation protocol by Friday. This is a synthetic scientific review. The pilot cohort contains forty two samples.')
} finally { $speech.Dispose() }
& $Ffmpeg -nostdin -hide_banner -loglevel error -loop 1 -i (Join-Path $PSScriptRoot 'scientific-ocr.png') `
    -i (Join-Path $OutputDirectory 'synthetic-speech.wav') -vf "fps=10,negate=enable='gte(t,12)'" `
    -af apad -t 24 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a aac -y `
    (Join-Path $OutputDirectory 'synthetic-slides.mp4')
if ($LASTEXITCODE -ne 0) { throw 'Synthetic video generation failed.' }

# A separate David/Zira/David (or first two installed voices) fixture tests clustering.
$enumerator = New-Object System.Speech.Synthesis.SpeechSynthesizer
$voices = $enumerator.GetInstalledVoices()
$enumerator.Dispose()
if ($voices.Count -ge 2) {
    for ($voiceIndex = 0; $voiceIndex -lt 2; $voiceIndex++) {
        $voice = New-Object System.Speech.Synthesis.SpeechSynthesizer
        try {
            $voice.SelectVoice($voices[$voiceIndex].VoiceInfo.Name)
            $voice.SetOutputToWaveFile((Join-Path $OutputDirectory ('speaker-' + $voiceIndex + '.wav')))
            $voice.Speak('The study cohort contains forty two samples. We need blinded controls before interpreting the results. The validation protocol is due on Friday.')
        } finally { $voice.Dispose() }
    }
    & $Ffmpeg -nostdin -hide_banner -loglevel error -i (Join-Path $OutputDirectory 'speaker-0.wav') `
        -i (Join-Path $OutputDirectory 'speaker-1.wav') -filter_complex '[0:a][1:a][0:a]concat=n=3:v=0:a=1,aresample=16000' `
        -ac 1 -c:a pcm_s16le -y (Join-Path $OutputDirectory 'two-voices.wav')
    if ($LASTEXITCODE -ne 0) { throw 'Synthetic two-voice generation failed.' }
} else { Write-Output 'Two installed Windows speech voices are required for the separate diarization fixture.' }
