cmake_minimum_required(VERSION 3.16)
project(jbl_quantum LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

if(NOT CMAKE_BUILD_TYPE)
  set(CMAKE_BUILD_TYPE Release)
endif()

add_executable(jbl
  src/main.cpp
  src/hid_backend.cpp
)

target_include_directories(jbl PRIVATE src)

find_package(Threads REQUIRED)
target_link_libraries(jbl PRIVATE Threads::Threads)

# Nice default output location: build/jbl
set_target_properties(jbl PROPERTIES RUNTIME_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR})