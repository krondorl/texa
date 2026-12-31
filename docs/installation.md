# Install and Run texa

Open the [texa GitHub Releases page](https://github.com/krondorl/texa/releases), choose a release, and download the ZIP under **Assets** that matches your operating system and processor.

| Operating system | Processor | ZIP file |
| --- | --- | --- |
| macOS 12 or later | Apple silicon | `texa-aarch64-apple-darwin.zip` |
| macOS 12 or later | Intel | `texa-x86_64-apple-darwin.zip` |
| Windows | x64 (Intel or AMD) | `texa-x86_64-pc-windows-msvc.zip` |
| Windows | ARM64 | `texa-aarch64-pc-windows-msvc.zip` |
| Linux | x86_64 (Intel or AMD) | `texa-x86_64-unknown-linux-musl.zip` |
| Linux | aarch64 (ARM64) | `texa-aarch64-unknown-linux-musl.zip` |

The release binaries have no publisher signature. macOS Gatekeeper or Microsoft Defender SmartScreen may show a warning. Only proceed past an unidentified-publisher warning if you downloaded the ZIP from the texa GitHub Releases page and trust the download.

Extract the entire ZIP and run texa from the extracted folder. The game reads `config.json` and the `data` folder relative to your current working directory.

## macOS

1. Double-click the ZIP in Finder to extract it.
2. Open Terminal. Type `cd ` (including the trailing space), drag the extracted folder from Finder into Terminal, then press Return.
3. Run the following commands.

   ```sh
   chmod u+x ./texa
   ./texa
   ```

If Gatekeeper blocks texa because it cannot verify the developer, open **System Settings → Privacy & Security** (**System Preferences → Security & Privacy → General** on macOS 12). Select **Open Anyway** if it appears for texa, confirm the prompt, and run `./texa` again if needed. [Apple’s Gatekeeper instructions](https://support.apple.com/en-us/102445)

## Windows

1. Right-click the ZIP in File Explorer, select **Extract All**, and choose a destination.
2. Open the extracted folder that contains `texa.exe`. Type `powershell` in the File Explorer address bar and press Enter to open PowerShell in that folder.
3. Run texa.

   ```powershell
   .\texa.exe
   ```

If SmartScreen shows **Windows protected your PC**, select **More info**, then **Run anyway** if that option is available. [Microsoft’s SmartScreen documentation](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)

## Linux

Open a terminal in the directory where you saved the ZIP. Run the following commands for x86_64. On ARM64, use `texa-aarch64-unknown-linux-musl.zip` in the first command.

```sh
unzip texa-x86_64-unknown-linux-musl.zip -d texa
cd texa
chmod u+x ./texa
./texa
```

You can also extract the ZIP with your file manager, then open a terminal in the extracted folder and run the last two commands.
