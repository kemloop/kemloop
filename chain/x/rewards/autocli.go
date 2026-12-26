package rewards

import (
	autocliv1 "cosmossdk.io/api/cosmos/autocli/v1"
)

// AutoCLIOptions describes the `kemloopd tx rewards` and `kemloopd query rewards`
// commands.
func (AppModule) AutoCLIOptions() *autocliv1.ModuleOptions {
	return &autocliv1.ModuleOptions{
		Tx: &autocliv1.ServiceCommandDescriptor{
			Service: "kemloop.rewards.v1.Msg",
			RpcCommandOptions: []*autocliv1.RpcCommandOptions{
				{
					RpcMethod:      "Report",
					Use:            "report [period]",
					Short:          "Report that a node is on in the current period",
					PositionalArgs: []*autocliv1.PositionalArgDescriptor{{ProtoField: "period"}},
				},
				{
					RpcMethod:      "SetWanted",
					Use:            "set-wanted [nodes]",
					Short:          "Say how many nodes the network needs (the operator of a test chain)",
					PositionalArgs: []*autocliv1.PositionalArgDescriptor{{ProtoField: "wanted"}},
				},
			},
		},
		Query: &autocliv1.ServiceCommandDescriptor{
			Service: "kemloop.rewards.v1.Query",
			RpcCommandOptions: []*autocliv1.RpcCommandOptions{
				{
					RpcMethod:      "Status",
					Use:            "status [wallet]",
					Short:          "Show the reward, the last periods and what a wallet earned",
					PositionalArgs: []*autocliv1.PositionalArgDescriptor{{ProtoField: "wallet", Optional: true}},
				},
			},
		},
	}
}
