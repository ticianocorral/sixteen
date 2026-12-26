#!/usr/bin/env python3
# Gera os PDFs desta pasta e a prévia da capa de cada um a partir dos HTML.
# Rodar no macOS com o Chrome instalado: python3 docs/pdf/gerar-pdfs.py
import os
import subprocess
import tempfile
from pathlib import Path

AQUI = Path(__file__).resolve().parent
CHROME = os.environ.get(
    "CHROME", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
PDFS = {
    "manual-do-jogador": "manual-do-jogador-sixteen",
    "por-dentro-do-console": "por-dentro-do-console-sixteen",
    "mini-curso-rust": "mini-curso-rust",
}

with tempfile.TemporaryDirectory() as tmp:
    for html, pdf in PDFS.items():
        for saida in (
            ["--no-pdf-header-footer", f"--print-to-pdf={AQUI / pdf}.pdf"],
            ["--hide-scrollbars", "--window-size=794,1123",
             f"--force-device-scale-factor={911 / 794}",
             f"--screenshot={AQUI / f'preview-{html}.png'}"],
        ):
            subprocess.run(
                [CHROME, "--headless=new", f"--user-data-dir={tmp}/perfil", "--no-first-run",
                 "--disable-background-networking", *saida, (AQUI / f"{html}.html").as_uri()],
                check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=60)
        print(f"{pdf}.pdf ok ({(AQUI / f'{pdf}.pdf').stat().st_size // 1024} KB)")
