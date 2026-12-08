cmake_minimum_required(VERSION 3.16)
project(tertaut_cpp_sdk LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

add_library(tertaut_cpp INTERFACE)
target_include_directories(tertaut_cpp INTERFACE
    ${CMAKE_CURRENT_SOURCE_DIR}/include
    ${CMAKE_CURRENT_SOURCE_DIR}/../../crates/tertaut-ffi/include
)
find_package(CURL QUIET)
if(CURL_FOUND)
    target_link_libraries(tertaut_cpp INTERFACE CURL::libcurl)
    target_compile_definitions(tertaut_cpp INTERFACE TERTAUT_WITH_CURL=1)
endif()
