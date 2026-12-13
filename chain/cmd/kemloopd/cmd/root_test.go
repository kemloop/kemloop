package cmd_test

import (
	"testing"

	"github.com/kemloop/kemloop/chain/cmd/kemloopd/cmd"
)

// The post-quantum key types must be the defaults: a node or an account made
// without extra flags has to be ML-DSA-65.
func TestMlDsaDefaults(t *testing.T) {
	root := cmd.NewRootCmd()
	cases := []struct {
		path       []string
		flag, want string
	}{
		{[]string{"init"}, "consensus-key-algo", "ml_dsa_65"},
		{[]string{"keys", "add"}, "key-type", "ml_dsa_65"},
		{[]string{"keys", "import-hex"}, "key-type", "ml_dsa_65"},
		{[]string{"testnet", "init-files"}, "consensus-key-algo", "ml_dsa_65"},
		{[]string{"testnet", "init-files"}, "key-type", "ml_dsa_65"},
	}
	for _, c := range cases {
		sub, _, err := root.Find(c.path)
		if err != nil {
			t.Fatalf("%v: %v", c.path, err)
		}
		f := sub.Flags().Lookup(c.flag)
		if f == nil {
			t.Fatalf("%v has no --%s", c.path, c.flag)
		}
		if f.DefValue != c.want {
			t.Errorf("%v --%s defaults to %q, want %q", c.path, c.flag, f.DefValue, c.want)
		}
	}
}
