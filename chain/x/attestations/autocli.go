package attestations

import (
	autocliv1 "cosmossdk.io/api/cosmos/autocli/v1"
)

// AutoCLIOptions describes the `kemloopd tx attestations` and
// `kemloopd query attestations` commands. Byte arguments accept a file path,
// hex or base64.
func (AppModule) AutoCLIOptions() *autocliv1.ModuleOptions {
	return &autocliv1.ModuleOptions{
		Tx: &autocliv1.ServiceCommandDescriptor{
			Service: "kemloop.attestations.v1.Msg",
			RpcCommandOptions: []*autocliv1.RpcCommandOptions{
				{
					RpcMethod:      "Submit",
					Use:            "submit [attestation]",
					Short:          "Submit one KLAT attestation (file, hex or base64)",
					PositionalArgs: []*autocliv1.PositionalArgDescriptor{{ProtoField: "attestation"}},
				},
				{
					RpcMethod: "SubmitBatch",
					Use:       "submit-batch [root] [count]",
					Short:     "Submit the Merkle root of a batch of attestations",
					PositionalArgs: []*autocliv1.PositionalArgDescriptor{
						{ProtoField: "root"},
						{ProtoField: "count"},
					},
				},
				{RpcMethod: "UpdateParams", Skip: true},
			},
		},
		Query: &autocliv1.ServiceCommandDescriptor{
			Service: "kemloop.attestations.v1.Query",
			RpcCommandOptions: []*autocliv1.RpcCommandOptions{
				{
					RpcMethod:      "Record",
					Use:            "record [digest-hex]",
					Short:          "Show a stored attestation by its SHA3-256 digest",
					PositionalArgs: []*autocliv1.PositionalArgDescriptor{{ProtoField: "digest"}},
				},
				{
					RpcMethod:      "ByReceipt",
					Use:            "by-receipt [receipt-digest-hex]",
					Short:          "List the attestations stored for a receipt",
					PositionalArgs: []*autocliv1.PositionalArgDescriptor{{ProtoField: "receipt"}},
				},
				{
					RpcMethod:      "Batch",
					Use:            "batch [id]",
					Short:          "Show a batch root",
					PositionalArgs: []*autocliv1.PositionalArgDescriptor{{ProtoField: "id"}},
				},
				{
					RpcMethod: "VerifyInclusion",
					Use:       "verify-inclusion [batch-id] [leaf-hex] [index] [sibling-hex]...",
					Short:     "Check a Merkle path from an attestation digest to a batch root",
					PositionalArgs: []*autocliv1.PositionalArgDescriptor{
						{ProtoField: "batch_id"},
						{ProtoField: "leaf"},
						{ProtoField: "index"},
						{ProtoField: "path", Varargs: true},
					},
				},
				{RpcMethod: "Params", Use: "params", Short: "Show the module parameters"},
			},
		},
	}
}
