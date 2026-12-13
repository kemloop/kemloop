#!/usr/bin/env python3
"""Extract the ML-KEM-768 and ML-DSA-65 test cases from NIST's ACVP server vectors.

Usage:
    python3 extract_acvp.py ml-kem KEYGEN_JSON ENCAPDECAP_JSON OUTPUT_JSON
    python3 extract_acvp.py ml-dsa KEYGEN_JSON SIGGEN_JSON SIGVER_JSON OUTPUT_JSON

Inputs are the `internalProjection.json` files from
https://github.com/usnistgov/ACVP-Server/tree/master/gen-val/json-files
(directories `ML-KEM-keyGen-FIPS203`, `ML-KEM-encapDecap-FIPS203`,
`ML-DSA-keyGen-FIPS204`, `ML-DSA-sigGen-FIPS204`, `ML-DSA-sigVer-FIPS204`).
The output keeps only ML-KEM-768 / ML-DSA-65 (for ML-DSA, only the external
interface in pure mode, which is what Kemloop uses) and is what
`crates/pq-crypto` tests load. Uses only the Python standard library.
"""

import hashlib
import json
import sys

PARAMETER_SET = "ML-KEM-768"


def sha256(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def ml_dsa(keygen_path, siggen_path, sigver_path, out_path):
    def load(p):
        with open(p) as f:
            return json.load(f)

    def groups(doc):
        for g in doc["testGroups"]:
            if g["parameterSet"] != "ML-DSA-65":
                continue
            yield g

    out = {
        "description": "NIST ACVP ML-DSA-65 vectors (FIPS 204), external interface, pure mode; extracted by extract_acvp.py",
        "source": "https://github.com/usnistgov/ACVP-Server/tree/master/gen-val/json-files",
        "source_sha256": {
            "ML-DSA-keyGen-FIPS204/internalProjection.json": sha256(keygen_path),
            "ML-DSA-sigGen-FIPS204/internalProjection.json": sha256(siggen_path),
            "ML-DSA-sigVer-FIPS204/internalProjection.json": sha256(sigver_path),
        },
        "keygen": [],
        "siggen": [],
        "sigver": [],
    }
    for g in groups(load(keygen_path)):
        for t in g["tests"]:
            out["keygen"].append({"tcId": t["tcId"], "seed": t["seed"], "pk": t["pk"], "sk": t["sk"]})
    for g in groups(load(siggen_path)):
        if g.get("signatureInterface") != "external" or g.get("preHash") != "pure":
            continue
        for t in g["tests"]:
            out["siggen"].append({
                "tcId": t["tcId"], "sk": t["sk"], "pk": t["pk"], "message": t["message"],
                "context": t["context"], "rnd": t.get("rnd", "00" * 32), "signature": t["signature"],
            })
    for g in groups(load(sigver_path)):
        if g.get("signatureInterface") != "external" or g.get("preHash") != "pure":
            continue
        for t in g["tests"]:
            out["sigver"].append({
                "tcId": t["tcId"], "pk": t["pk"], "message": t["message"], "context": t["context"],
                "signature": t["signature"], "valid": t["testPassed"], "reason": t["reason"],
            })
    with open(out_path, "w") as f:
        json.dump(out, f, indent=1)
        f.write("\n")


def ml_kem(keygen_path, encdec_path, out_path):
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
    if len(sys.argv) == 5 and sys.argv[1] == "ml-kem":
        ml_kem(*sys.argv[2:])
    elif len(sys.argv) == 6 and sys.argv[1] == "ml-dsa":
        ml_dsa(*sys.argv[2:])
    else:
        raise SystemExit(__doc__)
