# Industrial print production

The offline paperback exporter supports black-ink white and cream paper, no-bleed interiors, and three trim sizes. Install Ghostscript, Poppler, DejaVu Sans (or provide a licensed embeddable TTF via PUZZLEFOUNDRY_COVER_FONT), and pip install -r scripts/print-requirements.txt.

Run:
```
python scripts/print_edition.py target/release/puzzlefoundry records edition --title "Logic Puzzle Treasury" --author "Your imprint" --rights "Copyright 2026 Your imprint" --trim 6x9 --paper cream --theme forest
```

All input records must be premium records. The native Rust book renderer verifies each proof. The exporter snapshots records, creates front matter and family instructions, calculates alternating safe areas from the final page count, adds a vector full-wrap cover and reserves space for the vendor barcode. The output contains two PDFs, a manifest, ink-bound and font preflight evidence, and raster previews. It does not purchase ISBNs, supply barcodes, or upload books.

Design scope: ASCII metadata, three cover themes, one puzzle per page, no-bleed interiors only. KDP constraints sourced from https://kdp.amazon.com/en_US/help/topic/GVBQ3CMEQW3W2VL6 and https://kdp.amazon.com/en_US/help/topic/G201857950. Vendor approval still requires the vendor's own previewer and a proof copy. The automated bounds check is not a substitute for editorial review.
