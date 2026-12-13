package types

import (
	"bytes"
	"crypto/mlkem"
	"crypto/sha256"
	"fmt"

	errorsmod "cosmossdk.io/errors"
)

const (
	// VerifyingKeyLen is the length of a raw ML-DSA-65 verifying key (FIPS 204).
	VerifyingKeyLen = 1952
	// ReceiveKeyLen is the length of a KLPK-encoded ML-KEM-768 key: 7-byte
	// prefix plus the 1184-byte encapsulation key (spec/02-envelope.md).
	ReceiveKeyLen = 7 + mlkem.EncapsulationKeySize768
	// AddressLen is the length of an address in bytes (ADR 0007).
	AddressLen = 20
)

// ReceiveKeyPrefix is "KLPK" ‖ version 0x01 ‖ suite 0x0001.
var ReceiveKeyPrefix = []byte{'K', 'L', 'P', 'K', 0x01, 0x00, 0x01}

// AddressOf derives the address of an ML-DSA-65 verifying key:
// SHA-256(verifying_key)[0..20], as in pq_crypto::Address and the Cosmos SDK
// ml_dsa_65 key type.
func AddressOf(verifyingKey []byte) []byte {
	sum := sha256.Sum256(verifyingKey)
	return sum[:AddressLen]
}

// ValidateVerifyingKey checks the length of a raw ML-DSA-65 verifying key.
func ValidateVerifyingKey(vk []byte) error {
	if len(vk) != VerifyingKeyLen {
		return errorsmod.Wrapf(ErrInvalidVerifyingKey, "got %d bytes, want %d", len(vk), VerifyingKeyLen)
	}
	return nil
}

// ValidateReceiveKey checks a KLPK-encoded ML-KEM-768 encapsulation key,
// including the FIPS 203 modulus check done by crypto/mlkem.
func ValidateReceiveKey(k []byte) error {
	if len(k) != ReceiveKeyLen {
		return errorsmod.Wrapf(ErrInvalidReceiveKey, "got %d bytes, want %d", len(k), ReceiveKeyLen)
	}
	if !bytes.Equal(k[:len(ReceiveKeyPrefix)], ReceiveKeyPrefix) {
		return errorsmod.Wrap(ErrInvalidReceiveKey, "not a KLPK ML-KEM-768 key")
	}
	if _, err := mlkem.NewEncapsulationKey768(k[len(ReceiveKeyPrefix):]); err != nil {
		return errorsmod.Wrap(ErrInvalidReceiveKey, err.Error())
	}
	return nil
}

// ValidateReceiveKeys checks a list of receive keys against the limit and for
// duplicates.
func ValidateReceiveKeys(keys [][]byte, limit uint32) error {
	if uint64(len(keys)) > uint64(limit) {
		return errorsmod.Wrapf(ErrTooManyReceiveKeys, "got %d, limit %d", len(keys), limit)
	}
	seen := make(map[string]struct{}, len(keys))
	for i, k := range keys {
		if err := ValidateReceiveKey(k); err != nil {
			return fmt.Errorf("receive key %d: %w", i, err)
		}
		if _, dup := seen[string(k)]; dup {
			return errorsmod.Wrapf(ErrInvalidReceiveKey, "receive key %d is a duplicate", i)
		}
		seen[string(k)] = struct{}{}
	}
	return nil
}
