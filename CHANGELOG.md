# Shock Convert 1.0.0

- Combine PDFs from File Explorer. Drag files into order, review page counts and choose an output name.
- Keep bookmark hierarchies and editable AcroForm fields. Each input has its own group so identically named fields stay independent.
- Attach signed originals for separate verification. The merged document is unsigned. Attachments include the complete original files and their metadata.
- Use the new blue and mint icon to find Shock Convert in Windows. The website now includes interactive image and PDF demos.
- Fix a Windows notification crash that could occur after image conversion.

## Upgrading from 0.2.0

Run the new installer under the same Windows account. The installation location, WinGet ID and user presets stay the same. When the new version reaches the WinGet catalog, you can also run `winget upgrade --id SuleymanKara.ShockConvert --exact`.

## PDF limitations

Encrypted files are unsupported. XFA, scripts and calculations tied to original field names may not work. Keep the original documents.
