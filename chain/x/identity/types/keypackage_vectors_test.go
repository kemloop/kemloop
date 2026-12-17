package types_test

import (
	"bytes"
	"crypto/sha256"
	"encoding/binary"
	"testing"

	"github.com/cloudflare/circl/sign/mldsa/mldsa65"

	"github.com/kemloop/kemloop/chain/internal/vectors"
)

// tlsReader reads the TLS presentation language of RFC 9420 §2.1.
type tlsReader struct {
	b   []byte
	pos int
	err bool
}

func (r *tlsReader) take(n int) []byte {
	if r.err || n < 0 || r.pos+n > len(r.b) {
		r.err = true
		return nil
	}
	out := r.b[r.pos : r.pos+n]
	r.pos += n
	return out
}

func (r *tlsReader) uint(n int) uint64 {
	var v uint64
	for _, c := range r.take(n) {
		v = v<<8 | uint64(c)
	}
	return v
}

// vec reads an opaque vector with a variable-length size (RFC 9420 §2.1.2).
func (r *tlsReader) vec() []byte {
	if r.err || r.pos >= len(r.b) {
		r.err = true
		return nil
	}
	n := 1 << (r.b[r.pos] >> 6)
	if n > 4 {
		r.err = true
		return nil
	}
	size := r.uint(n) & (1<<(8*n-2) - 1)
	return r.take(int(size))
}

func varintVec(b []byte) []byte {
	n := len(b)
	switch {
	case n < 1<<6:
		return append([]byte{byte(n)}, b...)
	case n < 1<<14:
		return append([]byte{byte(n>>8) | 0x40, byte(n)}, b...)
	default:
		var h [4]byte
		binary.BigEndian.PutUint32(h[:], uint32(n)|0x80000000)
		return append(h[:], b...)
	}
}

// boundAccount applies the identity binding of spec/06 §2: a 20-byte
// credential must be the address of the signature key; a longer one must be a
// device certificate (spec/01 §6), signed by the account key, that certifies
// the signature key. It returns the account address.
func boundAccount(credential, sigKey []byte) ([]byte, bool) {
	if len(credential) == 20 {
		h := sha256.Sum256(sigKey)
		return credential, bytes.Equal(h[:20], credential)
	}
	accountKey, ok := checkKLDC(credential, []byte("kemloop/device/v1"))
	if !ok || !bytes.Equal(credential[7+mldsa65.PublicKeySize:7+2*mldsa65.PublicKeySize], sigKey) {
		return nil, false
	}
	h := sha256.Sum256(accountKey)
	return h[:20], true
}

// signContent is the SignContent of RFC 9420 §5.1.2 (SignWithLabel).
func signContent(label string, content []byte) []byte {
	return append(varintVec([]byte("MLS 1.0 "+label)), varintVec(content)...)
}

// TestKeyPackageVectors checks the key packages of
// spec/test-vectors/kemloop/conversations-v1.json with code that shares nothing
// with the Rust crates: it parses each key package from RFC 9420 alone,
// verifies the leaf node and key package signatures with Cloudflare CIRCL
// (ML-DSA-65, empty context), and checks the Kemloop identity binding of
// spec/06 §2: the credential is SHA-256(signature key)[0..20], the same address
// the chain registers in x/identity, or a device certificate for the signature
// key, whose signature is verified here too.
func TestKeyPackageVectors(t *testing.T) {
	kps, at := vectors.ConversationKeyPackages(t)
	if len(kps) == 0 {
		t.Fatal("no vectors")
	}
	prefix := []byte{'K', 'L', 'C', 'M', 0x01, 0x04, 0x01, 0x01}
	for _, kp := range kps {
		if !bytes.HasPrefix(kp.Frame, prefix) {
			t.Fatalf("%s: not a key package frame", kp.Name)
		}
		r := &tlsReader{b: kp.Frame[len(prefix):]}
		if r.uint(2) != 1 || r.uint(2) != 5 { // MLS 1.0, mls_key_package
			t.Fatalf("%s: not an MLS key package", kp.Name)
		}
		tbsStart := r.pos
		if r.uint(2) != 1 || r.uint(2) != 0x0021 {
			t.Fatalf("%s: wrong version or cipher suite", kp.Name)
		}
		r.vec() // init key
		leafStart := r.pos
		r.vec() // encryption key
		sigKey := r.vec()
		if r.uint(2) != 1 {
			t.Fatalf("%s: credential is not basic", kp.Name)
		}
		identity := r.vec()
		for range 5 { // capabilities
			r.vec()
		}
		if r.uint(1) != 1 {
			t.Fatalf("%s: leaf node source is not key_package", kp.Name)
		}
		notBefore, notAfter := r.uint(8), r.uint(8)
		r.vec() // leaf node extensions
		leafTBS := r.b[leafStart:r.pos]
		leafSig := r.vec()
		r.vec() // key package extensions
		kpTBS := r.b[tbsStart:r.pos]
		kpSig := r.vec()
		if r.err || r.pos != len(r.b) {
			t.Fatalf("%s: malformed key package", kp.Name)
		}
		if notBefore > at || at > notAfter {
			t.Errorf("%s: lifetime does not cover generation time", kp.Name)
		}

		if !bytes.Equal(sigKey, kp.SignatureKey) || !bytes.Equal(identity, kp.Credential) {
			t.Fatalf("%s: signature key or credential differs from the stated one", kp.Name)
		}
		var pk mldsa65.PublicKey
		if err := pk.UnmarshalBinary(sigKey); err != nil {
			t.Fatalf("%s: signature key: %v", kp.Name, err)
		}
		// Both signatures are valid, the forged key package's included: the
		// forgery is caught only by the identity binding.
		if !mldsa65.Verify(&pk, signContent("LeafNodeTBS", leafTBS), nil, leafSig) {
			t.Errorf("%s: leaf node signature does not verify", kp.Name)
		}
		if !mldsa65.Verify(&pk, signContent("KeyPackageTBS", kpTBS), nil, kpSig) {
			t.Errorf("%s: key package signature does not verify", kp.Name)
		}
		account, bound := boundAccount(identity, sigKey)
		if bound != kp.Valid {
			t.Errorf("%s: identity binding is %v, want %v", kp.Name, bound, kp.Valid)
		}
		if bound && !bytes.Equal(account, kp.Address) {
			t.Errorf("%s: credential speaks for %x, want %x", kp.Name, account, kp.Address)
		}
	}
}
