package types_test

import (
	"bytes"
	"crypto/sha256"
	"encoding/binary"
	"testing"

	"github.com/cloudflare/circl/sign/mldsa/mldsa65"

	"github.com/kemloop/kemloop/chain/internal/vectors"
)

// checkKLDC decodes a device certificate (spec/01 §6) and verifies its
// signature with Cloudflare CIRCL. It returns the account key on success.
func checkKLDC(b, ctx []byte) ([]byte, bool) {
	const vk, sig = mldsa65.PublicKeySize, mldsa65.SignatureSize
	prefix := []byte{'K', 'L', 'D', 'C', 0x01, 0x01, 0x01}
	if len(b) != 7+2*vk+8+sig || !bytes.HasPrefix(b, prefix) {
		return nil, false
	}
	account := b[7 : 7+vk]
	var pk mldsa65.PublicKey
	if pk.UnmarshalBinary(account) != nil {
		return nil, false
	}
	signed := len(b) - sig
	return account, mldsa65.Verify(&pk, b[:signed], ctx, b[signed:])
}

// TestDeviceVectors rebuilds every certificate of
// spec/test-vectors/kemloop/device-v1.json from its seeds with Cloudflare CIRCL
// (deterministic ML-DSA-65, byte for byte), and checks that the invalid
// encodings are refused.
func TestDeviceVectors(t *testing.T) {
	valid, invalid, ctx := vectors.DeviceCertificates(t)
	if len(valid) == 0 || len(invalid) == 0 {
		t.Fatal("no vectors")
	}
	for _, c := range valid {
		var as, ds [mldsa65.SeedSize]byte
		copy(as[:], c.AccountSeed)
		copy(ds[:], c.DeviceSeed)
		apk, ask := mldsa65.NewKeyFromSeed(&as)
		dpk, _ := mldsa65.NewKeyFromSeed(&ds)
		araw, _ := apk.MarshalBinary()
		draw, _ := dpk.MarshalBinary()
		if !bytes.Equal(draw, c.DeviceKey) {
			t.Fatalf("device key of seed %x differs", c.DeviceSeed)
		}
		if h := sha256.Sum256(araw); !bytes.Equal(h[:20], c.AccountAddress) {
			t.Fatalf("account address of seed %x differs", c.AccountSeed)
		}
		msg := append([]byte{'K', 'L', 'D', 'C', 0x01, 0x01, 0x01}, araw...)
		msg = append(msg, draw...)
		msg = binary.BigEndian.AppendUint64(msg, c.IssuedAt)
		sig := make([]byte, mldsa65.SignatureSize)
		if err := mldsa65.SignTo(ask, msg, ctx, false, sig); err != nil {
			t.Fatal(err)
		}
		if want := append(msg, sig...); !bytes.Equal(want, c.KLDC) {
			t.Errorf("certificate for device %x differs from CIRCL's", c.DeviceSeed)
		}
		if _, ok := checkKLDC(c.KLDC, ctx); !ok {
			t.Errorf("certificate for device %x does not verify", c.DeviceSeed)
		}
	}
	for i, b := range invalid {
		if _, ok := checkKLDC(b, ctx); ok {
			t.Errorf("invalid case %d was accepted", i)
		}
	}
}
