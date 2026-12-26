package app_test

import (
	"testing"
	"time"

	"github.com/stretchr/testify/require"

	sdkmath "cosmossdk.io/math"

	sdk "github.com/cosmos/cosmos-sdk/types"
	minttypes "github.com/cosmos/cosmos-sdk/x/mint/types"

	"github.com/kemloop/kemloop/chain/app"
	"github.com/kemloop/kemloop/chain/x/rewards/keeper"
	"github.com/kemloop/kemloop/chain/x/rewards/types"
)

type rewardsFixture struct {
	fixture
	msg      types.MsgServer
	query    types.QueryServer
	operator string
}

func setupRewards(t *testing.T, fund int64, wanted uint64) *rewardsFixture {
	t.Helper()
	f := setup(t)
	_, operator := newKey(t)
	p := types.DefaultParams()
	p.Operator = operator
	require.NoError(t, f.app.RewardsKeeper.InitGenesis(f.ctx, *types.NewGenesis(p, wanted)))
	coins := sdk.NewCoins(sdk.NewCoin(app.BondDenom, sdkmath.NewInt(fund)))
	require.NoError(t, f.app.BankKeeper.MintCoins(f.ctx, minttypes.ModuleName, coins))
	require.NoError(t, f.app.BankKeeper.SendCoinsFromModuleToModule(f.ctx, minttypes.ModuleName, types.ModuleName, coins))
	r := &rewardsFixture{
		fixture: f, operator: operator,
		msg:   keeper.NewMsgServer(f.app.RewardsKeeper),
		query: keeper.NewQueryServer(f.app.RewardsKeeper),
	}
	require.NoError(t, f.app.RewardsKeeper.EndBlock(r.ctx)) // the first block starts the clock
	return r
}

// period reports for each wallet and ends the period.
func (r *rewardsFixture) period(t *testing.T, wallets ...string) types.PeriodResult {
	t.Helper()
	s, err := r.app.RewardsKeeper.State.Get(r.ctx)
	require.NoError(t, err)
	for _, w := range wallets {
		_, err := r.msg.Report(r.ctx, &types.MsgReport{Wallet: w, Period: s.Period})
		require.NoError(t, err)
	}
	r.ctx = r.ctx.WithBlockTime(r.ctx.BlockTime().Add(300 * time.Second))
	require.NoError(t, r.app.RewardsKeeper.EndBlock(r.ctx))
	result, err := r.app.RewardsKeeper.Results.Get(r.ctx, s.Period)
	require.NoError(t, err)
	return result
}

func (r *rewardsFixture) balance(t *testing.T, wallet string) int64 {
	t.Helper()
	addr, err := sdk.AccAddressFromBech32(wallet)
	require.NoError(t, err)
	return r.app.BankKeeper.GetBalance(r.ctx, addr, app.BondDenom).Amount.Int64()
}

func TestRewardsPayTheNodesThatReported(t *testing.T) {
	r := setupRewards(t, 1_000_000_000_000, 1)
	_, alice := newKey(t)
	_, bob := newKey(t)
	first := r.period(t, alice)
	// One node wanted and one on: everything is in use and the price rises 3 %.
	require.EqualValues(t, 10_300_000, first.Price)
	require.EqualValues(t, 10_300_000, r.balance(t, alice))
	require.Zero(t, r.balance(t, bob))

	second := r.period(t, alice, bob)
	require.EqualValues(t, 2, second.Nodes)
	st, err := r.query.Status(r.ctx, &types.QueryStatusRequest{Wallet: bob})
	require.NoError(t, err)
	require.EqualValues(t, second.Price, st.Earned)
	require.EqualValues(t, 1_000_000_000_000-first.Paid-second.Paid, st.Fund)
	require.False(t, st.Reported)
	require.EqualValues(t, 3, st.State.Period)
	require.EqualValues(t, 2, st.Results[0].Period, "newest first")
}

func TestRewardsReportRules(t *testing.T) {
	r := setupRewards(t, 1_000_000_000, 1)
	_, w := newKey(t)
	_, err := r.msg.Report(r.ctx, &types.MsgReport{Wallet: w, Period: 2})
	require.ErrorIs(t, err, types.ErrWrongPeriod)
	_, err = r.msg.Report(r.ctx, &types.MsgReport{Wallet: w, Period: 1})
	require.NoError(t, err)
	_, err = r.msg.Report(r.ctx, &types.MsgReport{Wallet: w, Period: 1})
	require.ErrorIs(t, err, types.ErrDuplicate)

	_, err = r.msg.SetWanted(r.ctx, &types.MsgSetWanted{Operator: w, Wanted: 5})
	require.ErrorIs(t, err, types.ErrUnauthorized)
	_, err = r.msg.SetWanted(r.ctx, &types.MsgSetWanted{Operator: r.operator, Wanted: types.MaxWanted + 1})
	require.ErrorIs(t, err, types.ErrInvalidWanted)
	_, err = r.msg.SetWanted(r.ctx, &types.MsgSetWanted{Operator: r.operator, Wanted: 5})
	require.NoError(t, err)
}

func TestRewardsFollowWhatIsWanted(t *testing.T) {
	r := setupRewards(t, 1_000_000_000_000_000, 100)
	_, w := newKey(t)
	last := r.period(t, w)
	for range 60 {
		next := r.period(t, w)
		require.LessOrEqual(t, next.Price, last.Price*103/100)
		last = next
	}
	require.EqualValues(t, 40_000_000, last.Price, "at most 4 times the start")

	_, err := r.msg.SetWanted(r.ctx, &types.MsgSetWanted{Operator: r.operator})
	require.NoError(t, err)
	for range 400 {
		last = r.period(t, w)
	}
	require.EqualValues(t, 2_500_000, last.Price, "at least a quarter of the start")
	st, err := r.query.Status(r.ctx, &types.QueryStatusRequest{})
	require.NoError(t, err)
	require.Len(t, st.Results, types.KeptResults)
}

func TestRewardsNeverEmptyTheFund(t *testing.T) {
	r := setupRewards(t, 1_000_000, 10)
	_, a := newKey(t)
	_, b := newKey(t)
	require.EqualValues(t, 1_000, r.period(t, a, b).Paid, "0.1 % of the fund")
	require.EqualValues(t, 500, r.balance(t, a))
	require.Zero(t, r.period(t).Paid, "nobody reported")
}

func TestRewardsGenesisRoundTrip(t *testing.T) {
	r := setupRewards(t, 1_000_000_000_000, 3)
	_, w := newKey(t)
	r.period(t, w)
	_, err := r.msg.Report(r.ctx, &types.MsgReport{Wallet: w, Period: 2})
	require.NoError(t, err)
	gs, err := r.app.RewardsKeeper.ExportGenesis(r.ctx)
	require.NoError(t, err)
	require.NoError(t, gs.Validate(r.app.RewardsKeeper.AddressCodec()))
	require.Equal(t, []string{w}, gs.Reported)

	other := setup(t)
	require.NoError(t, other.app.RewardsKeeper.InitGenesis(other.ctx, *gs))
	again, err := other.app.RewardsKeeper.ExportGenesis(other.ctx)
	require.NoError(t, err)
	require.Equal(t, gs, again)
}
