#!/usr/bin/env bash
# Regenerates the Go code for the protobuf files under chain/proto.
#
# Needs: protoc (in the Nix dev shell) and protoc-gen-gocosmos, installed with
#   go install github.com/cosmos/gogoproto/protoc-gen-gocosmos@v1.7.2
# The imported .proto files come from the Go module cache, at the versions
# pinned in chain/go.mod, so no extra registry is needed.
#
# Run from anywhere:  chain/scripts/protocgen.sh
set -euo pipefail

cd "$(dirname "$0")/.."
go mod download github.com/cosmos/cosmos-sdk github.com/cosmos/gogoproto github.com/cosmos/cosmos-proto

mod() { go list -m -f '{{.Dir}}' "$1"; }
SDK=$(mod github.com/cosmos/cosmos-sdk)
GOGO=$(mod github.com/cosmos/gogoproto)
CPROTO=$(mod github.com/cosmos/cosmos-proto)

out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT

# One protoc run per package: the plugin needs all files of a run to share a
# Go package.
for dir in $(find proto -name '*.proto' -exec dirname {} \; | sort -u); do
  protoc -I proto -I "$SDK/proto" -I "$GOGO" -I "$CPROTO/proto" \
    --gocosmos_out=plugins=grpc,Mgoogle/protobuf/any.proto=github.com/cosmos/gogoproto/types/any:"$out" \
    "$dir"/*.proto
done

# protoc writes files under their go_package path.
cp -r "$out"/github.com/kemloop/kemloop/chain/x/. x/
echo "generated:"; (cd "$out/github.com/kemloop/kemloop/chain" && find . -name '*.pb.go' | sort)
