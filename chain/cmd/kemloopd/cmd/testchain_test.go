package cmd

import (
	"encoding/json"
	"os"
	"path/filepath"
	"testing"

	"github.com/stretchr/testify/require"

	svrcmd "github.com/cosmos/cosmos-sdk/server/cmd"
	authtypes "github.com/cosmos/cosmos-sdk/x/auth/types"
	banktypes "github.com/cosmos/cosmos-sdk/x/bank/types"
	genutiltypes "github.com/cosmos/cosmos-sdk/x/genutil/types"

	"github.com/kemloop/kemloop/chain/app"
	rewardstypes "github.com/kemloop/kemloop/chain/x/rewards/types"
)

func TestInitTestChain(t *testing.T) {
	home := t.TempDir()
	run := func() {
		root := NewRootCmd()
		root.SetArgs([]string{"init-test-chain", "--home", home})
		require.NoError(t, svrcmd.Execute(root, "", home))
	}
	run()
	seed, err := os.ReadFile(filepath.Join(home, operatorFile))
	require.NoError(t, err)
	require.Len(t, seed, 64)

	genesis, err := genutiltypes.AppGenesisFromFile(filepath.Join(home, "config", "genesis.json"))
	require.NoError(t, err)
	var state struct {
		Bank banktypes.GenesisState `json:"bank"`
		Mint struct {
			Params struct {
				Max string `json:"inflation_max"`
			} `json:"params"`
		} `json:"mint"`
	}
	require.NoError(t, json.Unmarshal(genesis.AppState, &state))
	supply := state.Bank.Supply.AmountOf(app.BondDenom)
	fund := authtypes.NewModuleAddress(rewardstypes.ModuleName).String()
	for _, b := range state.Bank.Balances {
		if b.Address == fund {
			require.Equal(t, supply.MulRaw(15).QuoRaw(100), b.Coins.AmountOf(app.BondDenom), "15 % of the coins")
			fund = ""
		}
	}
	require.Empty(t, fund, "the fund has its coins")
	require.Equal(t, "0.000000000000000000", state.Mint.Params.Max, "no more coins are made")

	run()
	again, err := os.ReadFile(filepath.Join(home, operatorFile))
	require.NoError(t, err)
	require.Equal(t, seed, again, "an existing chain is not replaced")
}
