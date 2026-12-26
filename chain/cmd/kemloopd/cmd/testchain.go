package cmd

import (
	"context"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"time"

	cmtcfg "github.com/cometbft/cometbft/config"
	cmttypes "github.com/cometbft/cometbft/types"
	"github.com/spf13/cobra"
	"golang.org/x/sync/errgroup"

	"cosmossdk.io/math"
	"cosmossdk.io/math/unsafe"
	"github.com/kemloop/kemloop/chain/app"
	rewardstypes "github.com/kemloop/kemloop/chain/x/rewards/types"

	"github.com/cosmos/cosmos-sdk/client"
	"github.com/cosmos/cosmos-sdk/client/flags"
	"github.com/cosmos/cosmos-sdk/client/tx"
	"github.com/cosmos/cosmos-sdk/codec"
	"github.com/cosmos/cosmos-sdk/crypto/hd"
	"github.com/cosmos/cosmos-sdk/crypto/keyring"
	"github.com/cosmos/cosmos-sdk/server"
	srvconfig "github.com/cosmos/cosmos-sdk/server/config"
	pruningtypes "github.com/cosmos/cosmos-sdk/store/v2/pruning/types"
	sdk "github.com/cosmos/cosmos-sdk/types"
	"github.com/cosmos/cosmos-sdk/types/module"
	authtypes "github.com/cosmos/cosmos-sdk/x/auth/types"
	banktypes "github.com/cosmos/cosmos-sdk/x/bank/types"
	"github.com/cosmos/cosmos-sdk/x/genutil"
	genutiltypes "github.com/cosmos/cosmos-sdk/x/genutil/types"
	minttypes "github.com/cosmos/cosmos-sdk/x/mint/types"
	stakingtypes "github.com/cosmos/cosmos-sdk/x/staking/types"
)

const (
	flagRPC        = "rpc-listen"
	flagPeriod     = "reward-period"
	flagWithParent = "with-parent"

	// operatorFile holds the seed of the test chain's operator, as KLIK
	// identities do: the same seed gives the same ML-DSA-65 key everywhere.
	operatorFile = "operator.seed"
	operatorName = "operator"

	testBlockTime = 3 * time.Second
	// Old blocks are deleted after about a day. Balances and the list of
	// transactions stay.
	testKeptBlocks = 28_800
)

// Coins of a new test chain, in TKEM. All of them exist from the start: 15 % are
// the fund that pays rewards (decided 2026-12-26), and no more are ever made.
const (
	testSupply = 1_000_000_000
	testFund   = testSupply / 100 * 15
	testStake  = 1_000_000
	testFaucet = testSupply - testFund - testStake

	// Nodes that the network needs at the start.
	testWanted = 1
)

// testChainCmd prepares a chain of a single validator for trying out payments and
// rewards on one computer, with coins that have no value.
func testChainCmd(basics module.BasicManager) *cobra.Command {
	cmd := &cobra.Command{
		Use:   "init-test-chain",
		Short: "Prepare a test chain of one validator in --home, unless there is one",
		Long: `Prepare a test chain with a single validator, whose coins have no value.

The operator's account gives away test coins and says how many nodes are wanted
(x/rewards); its seed is in <home>/operator.seed. Every port listens only on this
computer. Start the chain with "kemloopd start --home <home>".`,
		Args: cobra.NoArgs,
		RunE: func(cmd *cobra.Command, _ []string) error {
			clientCtx, err := client.GetClientQueryContext(cmd)
			if err != nil {
				return err
			}
			home, _ := cmd.Flags().GetString(flags.FlagHome)
			rpc, _ := cmd.Flags().GetString(flagRPC)
			period, _ := cmd.Flags().GetDuration(flagPeriod)
			cfg := server.GetServerContextFromCmd(cmd).Config
			return initTestChain(cmd.Context(), clientCtx, basics, cfg, home, rpc, period)
		},
	}
	cmd.Flags().String(flagRPC, "tcp://127.0.0.1:26657", "Address of the RPC server")
	cmd.Flags().Duration(flagPeriod, time.Duration(rewardstypes.DefaultParams().PeriodSeconds)*time.Second, "Length of a reward period")
	return cmd
}

func initTestChain(ctx context.Context, clientCtx client.Context, basics module.BasicManager, cfg *cmtcfg.Config, home, rpc string, period time.Duration) error {
	cfg.SetRoot(home)
	// Written last: without it, an earlier try did not finish.
	if _, err := os.Stat(filepath.Join(home, operatorFile)); err == nil {
		return nil
	} else if !errors.Is(err, os.ErrNotExist) {
		return err
	}
	for _, dir := range []string{"config", "data"} {
		if err := os.RemoveAll(filepath.Join(home, dir)); err != nil {
			return err
		}
	}
	cmtcfg.EnsureRoot(home)

	chainID := "kemloop-test-" + unsafe.Str(8)
	cfg.Moniker = "test"
	cfg.RPC.ListenAddress = rpc
	cfg.RPC.PprofListenAddress = ""
	cfg.P2P.ListenAddress = "tcp://127.0.0.1:0"
	cfg.P2P.PexReactor = false
	cfg.Consensus.TimeoutCommit = testBlockTime
	cfg.Storage.DiscardABCIResponses = true
	cmtcfg.WriteConfigFile(filepath.Join(home, "config", "config.toml"), cfg)

	appCfg := srvconfig.DefaultConfig()
	appCfg.MinGasPrices = "0" + app.BondDenom
	appCfg.Pruning = pruningtypes.PruningOptionEverything
	appCfg.MinRetainBlocks = testKeptBlocks
	// REST and gRPC stay closed: the app reaches the chain through its node.
	appCfg.API.Enable = false
	appCfg.GRPC.Enable = false
	srvconfig.SetConfigTemplate(srvconfig.DefaultConfigTemplate)
	srvconfig.WriteConfigFile(filepath.Join(home, "config", "app.toml"), appCfg)

	nodeID, valKey, err := genutil.InitializeNodeValidatorFilesFromMnemonicWithKeyType(cfg, "", cmttypes.ABCIPubKeyTypeMlDsa65)
	if err != nil {
		return err
	}
	seed := unsafe.Bytes(32)
	kb := keyring.NewInMemory(clientCtx.Codec)
	if err := kb.ImportPrivKeyHex(operatorName, hex.EncodeToString(seed), string(hd.MlDsa65Type)); err != nil {
		return err
	}
	record, err := kb.Key(operatorName)
	if err != nil {
		return err
	}
	operator, err := record.GetAddress()
	if err != nil {
		return err
	}

	coins := func(tkem int64) sdk.Coins {
		return sdk.NewCoins(sdk.NewCoin(app.BondDenom, sdk.TokensFromConsensusPower(tkem, sdk.DefaultPowerReduction)))
	}
	state := basics.DefaultGenesis(clientCtx.Codec)
	accounts, err := authtypes.PackAccounts([]authtypes.GenesisAccount{authtypes.NewBaseAccount(operator, nil, 0, 0)})
	if err != nil {
		return err
	}
	edit(clientCtx.Codec, state, authtypes.ModuleName, &authtypes.GenesisState{}, func(g *authtypes.GenesisState) {
		g.Accounts = accounts
	})
	edit(clientCtx.Codec, state, banktypes.ModuleName, &banktypes.GenesisState{}, func(g *banktypes.GenesisState) {
		g.Balances = banktypes.SanitizeGenesisBalances([]banktypes.Balance{
			{Address: operator.String(), Coins: coins(testStake + testFaucet)},
			{Address: authtypes.NewModuleAddress(rewardstypes.ModuleName).String(), Coins: coins(testFund)},
		})
		g.Supply = coins(testSupply)
	})
	// No new coins: rewards come only from the fund.
	edit(clientCtx.Codec, state, minttypes.ModuleName, &minttypes.GenesisState{}, func(g *minttypes.GenesisState) {
		g.Minter.Inflation = math.LegacyZeroDec()
		g.Params.InflationRateChange = math.LegacyZeroDec()
		g.Params.InflationMax = math.LegacyZeroDec()
		g.Params.InflationMin = math.LegacyZeroDec()
	})
	params := rewardstypes.DefaultParams()
	params.Operator = operator.String()
	params.PeriodSeconds = uint64(period / time.Second)
	rewards := rewardstypes.NewGenesis(params, testWanted)
	if err := rewards.Validate(clientCtx.TxConfig.SigningContext().AddressCodec()); err != nil {
		return err
	}
	state[rewardstypes.ModuleName] = clientCtx.Codec.MustMarshalJSON(rewards)

	msg, err := stakingtypes.NewMsgCreateValidator(
		sdk.ValAddress(operator).String(), valKey, coins(testStake)[0],
		stakingtypes.NewDescription("test", "", "", "", ""),
		stakingtypes.NewCommissionRates(math.LegacyZeroDec(), math.LegacyOneDec(), math.LegacyOneDec()),
		math.OneInt(),
	)
	if err != nil {
		return err
	}
	builder := clientCtx.TxConfig.NewTxBuilder()
	if err := builder.SetMsgs(msg); err != nil {
		return err
	}
	memo := nodeID + "@127.0.0.1:26656"
	builder.SetMemo(memo)
	factory := tx.Factory{}.WithChainID(chainID).WithMemo(memo).WithKeybase(kb).WithTxConfig(clientCtx.TxConfig)
	if err := tx.Sign(ctx, factory, operatorName, builder, true); err != nil {
		return err
	}
	gentx, err := clientCtx.TxConfig.TxJSONEncoder()(builder.GetTx())
	if err != nil {
		return err
	}
	edit(clientCtx.Codec, state, genutiltypes.ModuleName, &genutiltypes.GenesisState{}, func(g *genutiltypes.GenesisState) {
		g.GenTxs = []json.RawMessage{gentx}
	})

	if err := basics.ValidateGenesis(clientCtx.Codec, clientCtx.TxConfig, state); err != nil {
		return fmt.Errorf("the genesis is not valid: %w", err)
	}
	raw, err := json.MarshalIndent(state, "", "  ")
	if err != nil {
		return err
	}
	genesis := genutiltypes.NewAppGenesisWithVersion(chainID, raw)
	genesis.Consensus.Params = cmttypes.DefaultConsensusParams()
	genesis.Consensus.Params.Validator.PubKeyTypes = []string{cmttypes.ABCIPubKeyTypeMlDsa65}
	// Blocks younger than this are not deleted.
	genesis.Consensus.Params.Evidence.MaxAgeNumBlocks = testKeptBlocks
	genesis.Consensus.Params.Evidence.MaxAgeDuration = testKeptBlocks * testBlockTime
	if err := genesis.SaveAs(cfg.GenesisFile()); err != nil {
		return err
	}
	return os.WriteFile(filepath.Join(home, operatorFile), []byte(hex.EncodeToString(seed)), 0o600)
}

// edit changes the genesis state of a module.
func edit[T codec.ProtoMarshaler](cdc codec.Codec, state map[string]json.RawMessage, name string, g T, change func(T)) {
	cdc.MustUnmarshalJSON(state[name], g)
	change(g)
	state[name] = cdc.MustMarshalJSON(g)
}

// stopWithParent ends the node when standard input closes, which happens however
// the program that started it ends. Windows has no signal for that.
func stopWithParent(svrCtx *server.Context, _ client.Context, _ context.Context, g *errgroup.Group) error {
	if !svrCtx.Viper.GetBool(flagWithParent) {
		return nil
	}
	g.Go(func() error {
		_, _ = io.Copy(io.Discard, os.Stdin)
		// The server's own wait for a signal never ends, so do not wait for it.
		time.AfterFunc(5*time.Second, func() { os.Exit(0) })
		return errors.New("the program that started this node ended")
	})
	return nil
}
