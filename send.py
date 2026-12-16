"""Send one plain text message or document through the restricted SSH key."""
import argparse
import json
from pathlib import Path
import subprocess
import sys

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--text", default="")
    parser.add_argument("--file", type=Path)
    args = parser.parse_args()
    if not args.file and not args.text.strip():
        parser.error("specify --file or --text")
    data = b""
    if args.file:
        if not args.file.is_file() or not 0 < args.file.stat().st_size <= 50_000_000:
            parser.error("expected a regular file between 1 and 50,000,000 bytes")
        with args.file.open("rb") as stream:
            data = stream.read(50_000_001)
    header = {"file": args.file.name if args.file else "", "text": args.text}
    payload = json.dumps(header, ensure_ascii=False).encode() + b"\n" + data
    config = Path.home() / ".orca-send" / "config"
    result = subprocess.run(["ssh", "-T", "-F", str(config), "orca-send"],
                            input=payload, timeout=300, check=False)
    sys.exit(result.returncode)

if __name__ == "__main__":
    main()
