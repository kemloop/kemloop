#!/usr/bin/env python3
"""Extract the ML-KEM-768 test cases from NIST's ACVP server vectors.

Usage:
    python3 extract_acvp.py KEYGEN_JSON ENCAPDECAP_JSON OUTPUT_JSON

Inputs are the `internalProjection.json` files from
https://github.com/usnistgov/ACVP-Server/tree/master/gen-val/json-files
(directories `ML-KEM-keyGen-FIPS203` and `ML-KEM-encapDecap-FIPS203`).
The output keeps only ML-KEM-768 and is what `crates/pq-crypto` tests load.
Uses only the Python standard library.
"""

import hashlib
import json
import sys

PARAMETER_SET = "ML-KEM-768"


def sha256(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def main(keygen_path, encdec_path, out_path):
    with open(keygen_path) as f:
        keygen = json.load(f)
    with open(encdec_path) as f:
        encdec = json.load(f)

    out = {
        "description": "NIST ACVP ML-KEM-768 vectors (FIPS 203), extracted by extract_acvp.py",
        "source": "https://github.com/usnistgov/ACVP-Server/tree/master/gen-val/json-files",
        "source_sha256": {
            "ML-KEM-keyGen-FIPS203/internalProjection.json": sha256(keygen_path),
            "ML-KEM-encapDecap-FIPS203/internalProjection.json": sha256(encdec_path),
        },
        "keygen": [],
        "encapsulation": [],
        "decapsulation": [],
        "encapsulation_key_check": [],
        "decapsulation_key_check": [],
    }

    for group in keygen["testGroups"]:
        if group["parameterSet"] != PARAMETER_SET:
            continue
        for t in group["tests"]:
            out["keygen"].append(
                {"tcId": t["tcId"], "d": t["d"], "z": t["z"], "ek": t["ek"], "dk": t["dk"]}
            )

    for group in encdec["testGroups"]:
        if group["parameterSet"] != PARAMETER_SET:
            continue
        fn = group["function"]
        for t in group["tests"]:
            if fn == "encapsulation":
                out["encapsulation"].append(
                    {"tcId": t["tcId"], "ek": t["ek"], "m": t["m"], "c": t["c"], "k": t["k"]}
                )
            elif fn == "decapsulation":
                out["decapsulation"].append(
                    {"tcId": t["tcId"], "dk": t["dk"], "c": t["c"], "k": t["k"], "reason": t["reason"]}
                )
            elif fn == "encapsulationKeyCheck":
                out["encapsulation_key_check"].append(
                    {"tcId": t["tcId"], "ek": t["ek"], "valid": t["testPassed"], "reason": t["reason"]}
                )
            elif fn == "decapsulationKeyCheck":
                out["decapsulation_key_check"].append(
                    {"tcId": t["tcId"], "dk": t["dk"], "valid": t["testPassed"], "reason": t["reason"]}
                )
            else:
                raise SystemExit(f"unknown ACVP function {fn!r}")

    with open(out_path, "w") as f:
        json.dump(out, f, indent=1)
        f.write("\n")


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit(__doc__)
    main(*sys.argv[1:])
