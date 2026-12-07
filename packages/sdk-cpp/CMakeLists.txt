cmake_minimum_required(VERSION 3.16)
project(tertaut_cpp_sdk LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

add_library(tertaut_cpp INTERFACE)
target_include_directories(tertaut_cpp INTERFACE
    ${CMAKE_CURRENT_SOURCE_DIR}/include
    ${CMAKE_CURRENT_SOURCE_DIR}/../../crates/tertaut-ffi/include
)
