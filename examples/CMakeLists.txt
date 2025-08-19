cmake_minimum_required(VERSION 3.10)

# Set the project name
project(FluteFFI)

set(INCLUDE_DIR)

set(FLUTE_FFI_DIR ${CMAKE_CURRENT_SOURCE_DIR}/../target/debug) 
if(CMAKE_BUILD_TYPE STREQUAL "Release")
    set(FLUTE_FFI_DIR ${CMAKE_CURRENT_SOURCE_DIR}/../target/release) 
endif()

list(APPEND INCLUDE_DIR ${FLUTE_FFI_DIR})

include_directories(${INCLUDE_DIR})

# Add an executable target called 'my_executable'
add_executable(flute_ffi ffi.c)
target_link_libraries(flute_ffi PRIVATE m "${FLUTE_FFI_DIR}/libfluteffi.a")
