package identity

import (
	autocliv1 "cosmossdk.io/api/cosmos/autocli/v1"
)

// AutoCLIOptions describes the `kemloopd tx identity` and
// `kemloopd query identity` commands. Byte arguments accept a file path, hex
// or base64.
func (AppModule) AutoCLIOptions() *autocliv1.ModuleOptions {
	return &autocliv1.ModuleOptions{
		Tx: &autocliv1.ServiceCommandDescriptor{
			Service: "kemloop.identity.v1.Msg",
			RpcCommandOptions: []*autocliv1.RpcCommandOptions{
				{
					RpcMethod: "Register",
					Use:       "register [verifying-key] [receive-key]...",
					Short:     "Register the signer's identity: its ML-DSA-65 verifying key and its ML-KEM-768 receive keys",
					PositionalArgs: []*autocliv1.PositionalArgDescriptor{
						{ProtoField: "verifying_key"},
						{ProtoField: "receive_keys", Varargs: true},
					},
				},
				{
					RpcMethod:      "SetReceiveKeys",
					Use:            "set-receive-keys [receive-key]...",
					Short:          "Replace the signer's published receive keys",
					PositionalArgs: []*autocliv1.PositionalArgDescriptor{{ProtoField: "receive_keys", Varargs: true}},
				},
				{
					RpcMethod: "Revoke",
					Use:       "revoke",
					Short:     "Revoke the signer's identity for good",
				},
				{RpcMethod: "UpdateParams", Skip: true},
			},
		},
		Query: &autocliv1.ServiceCommandDescriptor{
			Service: "kemloop.identity.v1.Query",
			RpcCommandOptions: []*autocliv1.RpcCommandOptions{
				{
					RpcMethod:      "Identity",
					Use:            "identity [address]",
					Short:          "Show the identity registered for an address",
					PositionalArgs: []*autocliv1.PositionalArgDescriptor{{ProtoField: "address"}},
				},
				{RpcMethod: "Params", Use: "params", Short: "Show the module parameters"},
			},
		},
	}
}
