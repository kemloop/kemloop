// Adapted from the Cosmos SDK v0.55.2 simapp (Apache-2.0,
// https://github.com/cosmos/cosmos-sdk/tree/v0.55.2/simapp).

// Command kemloopd is the Kemloop chain node and its command line.
package main

import (
	"fmt"
	"os"

	clientv2helpers "cosmossdk.io/client/v2/helpers"
	"github.com/kemloop/kemloop/chain/app"
	"github.com/kemloop/kemloop/chain/cmd/kemloopd/cmd"

	svrcmd "github.com/cosmos/cosmos-sdk/server/cmd"
)

func main() {
	rootCmd := cmd.NewRootCmd()
	if err := svrcmd.Execute(rootCmd, clientv2helpers.EnvPrefix, app.DefaultNodeHome); err != nil {
		fmt.Fprintln(rootCmd.OutOrStderr(), err)
		os.Exit(1)
	}
}
