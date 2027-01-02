// Package vectors loads the shared test vectors in spec/test-vectors, so the
// Go code is checked against the same bytes as the Rust crates.
package vectors

import (
	"encoding/hex"
	"encoding/json"
	"os"
	"path/filepath"
	"runtime"
	"testing"
)

// Dir is the absolute path of spec/test-vectors/kemloop.
func Dir() string {
	_, file, _, _ := runtime.Caller(0)
	return filepath.Join(filepath.Dir(file), "..", "..", "..", "spec", "test-vectors", "kemloop")
}

func load(t testing.TB, name string, v any) {
	t.Helper()
	b, err := os.ReadFile(filepath.Join(Dir(), name))
	if err != nil {
		t.Fatalf("reading %s: %v", name, err)
	}
	if err := json.Unmarshal(b, v); err != nil {
		t.Fatalf("parsing %s: %v", name, err)
	}
}

func unhex(t testing.TB, s string) []byte {
	t.Helper()
	b, err := hex.DecodeString(s)
	if err != nil {
		t.Fatalf("bad hex: %v", err)
	}
	return b
}

// Attestation returns the KLAT vector of packet-v1.json. It is a "collected"
// attestation signed by the identity with seed [0xb0; 32] at time
// 1 800 000 600.
func Attestation(t testing.TB) []byte {
	var v struct {
		Attestation struct {
			Bytes string `json:"bytes"`
		} `json:"attestation"`
	}
	load(t, "packet-v1.json", &v)
	return unhex(t, v.Attestation.Bytes)
}

// EncapsulationKeys returns the raw ML-KEM-768 keys of envelope-v1.json.
func EncapsulationKeys(t testing.TB) [][]byte {
	var v struct {
		Vectors []struct {
			Ek string `json:"ek"`
		} `json:"vectors"`
	}
	load(t, "envelope-v1.json", &v)
	out := make([][]byte, len(v.Vectors))
	for i, x := range v.Vectors {
		out[i] = unhex(t, x.Ek)
	}
	return out
}

// IdentityKey is one key case of identity-v1.json.
type IdentityKey struct {
	Seed, KLIK, KLVK, Fingerprint, AddressHex []byte
	Address                                   string
}

// IdentitySignature is one signature case of identity-v1.json: a deterministic
// ML-DSA-65 signature (all-zero randomness) under a FIPS 204 context.
type IdentitySignature struct {
	Description                                     string
	Seed, Message, Context, Signature, WrongContext []byte
}

// Identity returns the keys and signatures of identity-v1.json (spec/01).
func Identity(t testing.TB) ([]IdentityKey, []IdentitySignature) {
	var v struct {
		Keys []struct {
			Seed        string `json:"seed"`
			KLIK        string `json:"klik"`
			KLVK        string `json:"klvk"`
			Fingerprint string `json:"fingerprint"`
			AddressHex  string `json:"address_hex"`
			Address     string `json:"address"`
		} `json:"keys"`
		Signatures []struct {
			Description  string `json:"description"`
			Seed         string `json:"seed"`
			Message      string `json:"message"`
			Context      string `json:"context"`
			Signature    string `json:"signature"`
			WrongContext string `json:"wrong_context"`
		} `json:"signatures"`
	}
	load(t, "identity-v1.json", &v)
	keys := make([]IdentityKey, len(v.Keys))
	for i, k := range v.Keys {
		keys[i] = IdentityKey{
			Seed: unhex(t, k.Seed), KLIK: unhex(t, k.KLIK), KLVK: unhex(t, k.KLVK),
			Fingerprint: unhex(t, k.Fingerprint), AddressHex: unhex(t, k.AddressHex),
			Address: k.Address,
		}
	}
	sigs := make([]IdentitySignature, len(v.Signatures))
	for i, s := range v.Signatures {
		sigs[i] = IdentitySignature{
			Description: s.Description, Seed: unhex(t, s.Seed), Message: unhex(t, s.Message),
			Context: unhex(t, s.Context), Signature: unhex(t, s.Signature),
			WrongContext: unhex(t, s.WrongContext),
		}
	}
	return keys, sigs
}

// ConversationKeyPackage is one key package case of conversations-v1.json: a
// KLCM frame holding an MLS key package, and whether its credential is bound to
// its signature key.
type ConversationKeyPackage struct {
	Name                                     string
	Frame, SignatureKey, Address, Credential []byte
	Valid                                    bool
}

// ConversationKeyPackages returns the key packages of conversations-v1.json and
// the time they were generated (Unix seconds).
func ConversationKeyPackages(t testing.TB) ([]ConversationKeyPackage, uint64) {
	var v struct {
		GeneratedAt uint64 `json:"generated_at"`
		KeyPackages []struct {
			Name         string `json:"name"`
			Frame        string `json:"frame"`
			SignatureKey string `json:"signature_key"`
			AddressHex   string `json:"address_hex"`
			Credential   string `json:"credential"`
			Valid        bool   `json:"valid"`
		} `json:"key_packages"`
	}
	load(t, "conversations-v1.json", &v)
	out := make([]ConversationKeyPackage, len(v.KeyPackages))
	for i, k := range v.KeyPackages {
		out[i] = ConversationKeyPackage{
			Name:         k.Name,
			Frame:        unhex(t, k.Frame),
			SignatureKey: unhex(t, k.SignatureKey),
			Address:      unhex(t, k.AddressHex),
			Credential:   unhex(t, k.Credential),
			Valid:        k.Valid,
		}
	}
	return out, v.GeneratedAt
}

// DeviceCertificate is one valid case of device-v1.json.
type DeviceCertificate struct {
	AccountSeed, DeviceSeed, AccountAddress, DeviceKey, KLDC []byte
	IssuedAt                                                 uint64
}

// DeviceCertificates returns the valid certificates of device-v1.json, the
// encodings that must be refused, and the signing context.
func DeviceCertificates(t testing.TB) ([]DeviceCertificate, [][]byte, []byte) {
	var v struct {
		Context string `json:"context"`
		Valid   []struct {
			AccountSeed string `json:"account_seed"`
			DeviceSeed  string `json:"device_seed"`
			AddressHex  string `json:"account_address_hex"`
			DeviceKey   string `json:"device_key"`
			IssuedAt    uint64 `json:"issued_at"`
			KLDC        string `json:"kldc"`
		} `json:"valid"`
		Invalid []struct {
			KLDC string `json:"kldc"`
		} `json:"invalid"`
	}
	load(t, "device-v1.json", &v)
	valid := make([]DeviceCertificate, len(v.Valid))
	for i, c := range v.Valid {
		valid[i] = DeviceCertificate{
			AccountSeed:    unhex(t, c.AccountSeed),
			DeviceSeed:     unhex(t, c.DeviceSeed),
			AccountAddress: unhex(t, c.AddressHex),
			DeviceKey:      unhex(t, c.DeviceKey),
			IssuedAt:       c.IssuedAt,
			KLDC:           unhex(t, c.KLDC),
		}
	}
	invalid := make([][]byte, len(v.Invalid))
	for i, c := range v.Invalid {
		invalid[i] = unhex(t, c.KLDC)
	}
	return valid, invalid, []byte(v.Context)
}

// DirectoryPrekey is one published one-time key of directory-v1.json.
type DirectoryPrekey struct {
	Kind                        byte
	Account, DeviceKey, Payload []byte
	CreatedAt, ExpiresAt        uint64
	KLPR                        []byte
}

// DirectoryQuery is one inbox query of directory-v1.json.
type DirectoryQuery struct {
	Account, DeviceKey, AfterPacket []byte
	AfterCreated, Time              uint64
	KLIQ                            []byte
}

// DirectoryObjects is the content of directory-v1.json.
type DirectoryObjects struct {
	AccountSeed, DeviceSeed     []byte
	PrekeyContext, InboxContext []byte
	Prekeys                     []DirectoryPrekey
	Queries                     []DirectoryQuery
	// Invalid maps "KLPR" or "KLIQ" to encodings that must be refused.
	Invalid map[string][][]byte
}

// Directory returns the published keys and inbox queries of directory-v1.json
// (spec/05 §7) and the encodings that must be refused.
func Directory(t testing.TB) DirectoryObjects {
	var v struct {
		AccountSeed   string `json:"account_seed"`
		DeviceSeed    string `json:"device_seed"`
		PrekeyContext string `json:"prekey_context"`
		InboxContext  string `json:"inbox_context"`
		Prekeys       []struct {
			Kind      byte   `json:"kind"`
			Account   string `json:"account_address_hex"`
			DeviceKey string `json:"device_key"`
			Created   uint64 `json:"created_at"`
			Expires   uint64 `json:"expires_at"`
			Payload   string `json:"payload"`
			KLPR      string `json:"klpr"`
		} `json:"prekeys"`
		Queries []struct {
			Account      string `json:"account_address_hex"`
			DeviceKey    string `json:"device_key"`
			AfterCreated uint64 `json:"after_created"`
			AfterPacket  string `json:"after_packet"`
			Time         uint64 `json:"time"`
			KLIQ         string `json:"kliq"`
		} `json:"inbox_queries"`
		Invalid []struct {
			Object string `json:"object"`
			Bytes  string `json:"bytes"`
		} `json:"invalid"`
	}
	load(t, "directory-v1.json", &v)
	d := DirectoryObjects{
		AccountSeed:   unhex(t, v.AccountSeed),
		DeviceSeed:    unhex(t, v.DeviceSeed),
		PrekeyContext: []byte(v.PrekeyContext),
		InboxContext:  []byte(v.InboxContext),
		Invalid:       map[string][][]byte{},
	}
	for _, k := range v.Prekeys {
		d.Prekeys = append(d.Prekeys, DirectoryPrekey{
			Kind: k.Kind, Account: unhex(t, k.Account), DeviceKey: unhex(t, k.DeviceKey),
			Payload: unhex(t, k.Payload), CreatedAt: k.Created, ExpiresAt: k.Expires,
			KLPR: unhex(t, k.KLPR),
		})
	}
	for _, q := range v.Queries {
		d.Queries = append(d.Queries, DirectoryQuery{
			Account: unhex(t, q.Account), DeviceKey: unhex(t, q.DeviceKey),
			AfterPacket: unhex(t, q.AfterPacket), AfterCreated: q.AfterCreated,
			Time: q.Time, KLIQ: unhex(t, q.KLIQ),
		})
	}
	for _, c := range v.Invalid {
		d.Invalid[c.Object] = append(d.Invalid[c.Object], unhex(t, c.Bytes))
	}
	return d
}

// Hello is one hello of sealed-v1.json (spec/05 §12.5).
type Hello struct {
	DeviceSeed, DeviceKey, Conversation, KLHI []byte
}

// Hellos returns the hellos of sealed-v1.json.
func Hellos(t testing.TB) []Hello {
	var v struct {
		Hellos []struct {
			DeviceSeed   string `json:"device_seed"`
			DeviceKey    string `json:"device_key"`
			Conversation string `json:"conversation"`
			KLHI         string `json:"klhi"`
		} `json:"hellos"`
	}
	load(t, "sealed-v1.json", &v)
	var out []Hello
	for _, h := range v.Hellos {
		out = append(out, Hello{
			DeviceSeed: unhex(t, h.DeviceSeed), DeviceKey: unhex(t, h.DeviceKey),
			Conversation: unhex(t, h.Conversation), KLHI: unhex(t, h.KLHI),
		})
	}
	return out
}
