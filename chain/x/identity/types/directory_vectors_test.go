package types_test

import (
	"bytes"
	"encoding/binary"
	"testing"

	"github.com/cloudflare/circl/sign/mldsa/mldsa65"

	"github.com/kemloop/kemloop/chain/internal/vectors"
)

const (
	vkLen  = mldsa65.PublicKeySize
	sigLen = mldsa65.SignatureSize
	// A KLPK key: "KLPK" ‖ 0x01 ‖ 0x0001 ‖ ML-KEM-768 encapsulation key (1184).
	klpkLen = 7 + 1184
)

var klpkPrefix = []byte{'K', 'L', 'P', 'K', 0x01, 0x00, 0x01}

// verifyTail checks the ML-DSA-65 signature at the end of b by the device key at offset.
func verifyTail(b []byte, offset int, ctx []byte) bool {
	if len(b) < offset+vkLen+sigLen {
		return false
	}
	var pk mldsa65.PublicKey
	if pk.UnmarshalBinary(b[offset:offset+vkLen]) != nil {
		return false
	}
	signed := len(b) - sigLen
	return mldsa65.Verify(&pk, b[:signed], ctx, b[signed:])
}

// checkKLPR applies the rules of spec/05 §7.2 that do not depend on a node's clock.
func checkKLPR(b, ctx []byte) bool {
	prefix := []byte{'K', 'L', 'P', 'R', 0x01, 0x01, 0x01}
	head := 7 + 1 + 20 + vkLen + 16
	if len(b) < head+4+sigLen || !bytes.HasPrefix(b, prefix) {
		return false
	}
	kind := b[7]
	created := binary.BigEndian.Uint64(b[head-16:])
	expires := binary.BigEndian.Uint64(b[head-8:])
	n := int(binary.BigEndian.Uint32(b[head:]))
	if n <= 0 || n > 32*1024 || len(b) != head+4+n+sigLen || expires <= created {
		return false
	}
	payload := b[head+4 : head+4+n]
	switch kind {
	case 1, 3:
		if n != klpkLen || !bytes.HasPrefix(payload, klpkPrefix) {
			return false
		}
	case 2, 4:
	default:
		return false
	}
	return verifyTail(b, 28, ctx)
}

func checkKLIQ(b, ctx []byte) bool {
	prefix := []byte{'K', 'L', 'I', 'Q', 0x01, 0x01, 0x01}
	return len(b) == 7+20+vkLen+8+32+8+sigLen && bytes.HasPrefix(b, prefix) && verifyTail(b, 27, ctx)
}

// TestDirectoryVectors rebuilds every published key and inbox query of
// spec/test-vectors/kemloop/directory-v1.json from its fields and seeds with
// Cloudflare CIRCL (deterministic ML-DSA-65, byte for byte), and checks that
// the invalid encodings are refused.
func TestDirectoryVectors(t *testing.T) {
	d := vectors.Directory(t)
	if len(d.Prekeys) == 0 || len(d.Queries) == 0 || len(d.Invalid["KLPR"]) == 0 || len(d.Invalid["KLIQ"]) == 0 {
		t.Fatal("no vectors")
	}
	signers := map[string]*mldsa65.PrivateKey{}
	for _, s := range [][]byte{d.AccountSeed, d.DeviceSeed} {
		var seed [mldsa65.SeedSize]byte
		copy(seed[:], s)
		pk, sk := mldsa65.NewKeyFromSeed(&seed)
		raw, _ := pk.MarshalBinary()
		signers[string(raw)] = sk
	}
	sign := func(device, msg, ctx []byte) []byte {
		sk, ok := signers[string(device)]
		if !ok {
			t.Fatalf("device key %x… is not derived from the seeds", device[:8])
		}
		sig := make([]byte, sigLen)
		if err := mldsa65.SignTo(sk, msg, ctx, false, sig); err != nil {
			t.Fatal(err)
		}
		return append(msg, sig...)
	}
	for i, k := range d.Prekeys {
		msg := []byte{'K', 'L', 'P', 'R', 0x01, 0x01, 0x01, k.Kind}
		msg = append(msg, k.Account...)
		msg = append(msg, k.DeviceKey...)
		msg = binary.BigEndian.AppendUint64(msg, k.CreatedAt)
		msg = binary.BigEndian.AppendUint64(msg, k.ExpiresAt)
		msg = binary.BigEndian.AppendUint32(msg, uint32(len(k.Payload)))
		msg = append(msg, k.Payload...)
		if !bytes.Equal(sign(k.DeviceKey, msg, d.PrekeyContext), k.KLPR) {
			t.Errorf("key %d differs from CIRCL's", i)
		}
		if !checkKLPR(k.KLPR, d.PrekeyContext) {
			t.Errorf("key %d is refused", i)
		}
	}
	for i, q := range d.Queries {
		msg := []byte{'K', 'L', 'I', 'Q', 0x01, 0x01, 0x01}
		msg = append(msg, q.Account...)
		msg = append(msg, q.DeviceKey...)
		msg = binary.BigEndian.AppendUint64(msg, q.AfterCreated)
		msg = append(msg, q.AfterPacket...)
		msg = binary.BigEndian.AppendUint64(msg, q.Time)
		if !bytes.Equal(sign(q.DeviceKey, msg, d.InboxContext), q.KLIQ) {
			t.Errorf("query %d differs from CIRCL's", i)
		}
		if !checkKLIQ(q.KLIQ, d.InboxContext) {
			t.Errorf("query %d is refused", i)
		}
	}
	for i, b := range d.Invalid["KLPR"] {
		if checkKLPR(b, d.PrekeyContext) {
			t.Errorf("invalid key %d was accepted", i)
		}
	}
	for i, b := range d.Invalid["KLIQ"] {
		if checkKLIQ(b, d.InboxContext) {
			t.Errorf("invalid query %d was accepted", i)
		}
	}
}
