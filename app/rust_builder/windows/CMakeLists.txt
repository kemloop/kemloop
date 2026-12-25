# Builds the Rust core with cargokit and bundles kemloop_bridge.dll with the app.
cmake_minimum_required(VERSION 3.14)

set(PROJECT_NAME "kemloop_bridge")
project(${PROJECT_NAME} LANGUAGES CXX)

include("../cargokit/cmake/cargokit.cmake")
apply_cargokit(${PROJECT_NAME} ../../rust kemloop_bridge "")

set(kemloop_bridge_bundled_libraries
  "${${PROJECT_NAME}_cargokit_lib}"
  PARENT_SCOPE
)
