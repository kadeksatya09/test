cmake_minimum_required(VERSION 3.10)
project(SatopiaServer C CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
if(NOT CMAKE_BUILD_TYPE)
  set(CMAKE_BUILD_TYPE Release)
endif()

# ---------- ENet ----------
include(CheckFunctionExists)
include(CheckStructHasMember)
include(CheckTypeSize)
check_function_exists(getaddrinfo HAS_GETADDRINFO)
check_function_exists(getnameinfo HAS_GETNAMEINFO)
check_function_exists(gethostbyaddr_r HAS_GETHOSTBYADDR_R)
check_function_exists(gethostbyname_r HAS_GETHOSTBYNAME_R)
check_function_exists(poll HAS_POLL)
check_function_exists(fcntl HAS_FCNTL)
check_function_exists(inet_pton HAS_INET_PTON)
check_function_exists(inet_ntop HAS_INET_NTOP)
check_struct_has_member("struct msghdr" msg_flags "sys/types.h;sys/socket.h" HAS_MSGHDR_FLAGS)
set(CMAKE_EXTRA_INCLUDE_FILES "sys/types.h" "sys/socket.h")
check_type_size("socklen_t" HAS_SOCKLEN_T BUILTIN_TYPES_ONLY)
unset(CMAKE_EXTRA_INCLUDE_FILES)

file(GLOB ENET_SRC third_party/enet/*.c)
add_library(enet STATIC ${ENET_SRC})
target_include_directories(enet PUBLIC third_party/enet/include)
foreach(flag GETADDRINFO GETNAMEINFO GETHOSTBYADDR_R GETHOSTBYNAME_R POLL FCNTL INET_PTON INET_NTOP MSGHDR_FLAGS)
  if(HAS_${flag})
    target_compile_definitions(enet PRIVATE HAS_${flag}=1)
  endif()
endforeach()
if(HAS_SOCKLEN_T)
  target_compile_definitions(enet PRIVATE HAS_SOCKLEN_T=1)
endif()
if(WIN32)
  target_link_libraries(enet PUBLIC ws2_32 winmm)
endif()

# ---------- libbcrypt ----------
add_library(bcrypt STATIC
  third_party/libbcrypt/bcrypt.c
  third_party/libbcrypt/base64.c
  third_party/libbcrypt/sha512.c
  third_party/libbcrypt/keccak.c
  third_party/libbcrypt/crypt_blowfish/crypt_blowfish.c
  third_party/libbcrypt/crypt_blowfish/crypt_gensalt.c
  third_party/libbcrypt/crypt_blowfish/wrapper.c)
target_include_directories(bcrypt PUBLIC third_party/libbcrypt)

# ---------- Satopia server ----------
add_executable(satopia-server src/server.cpp)
target_include_directories(satopia-server PRIVATE third_party)
target_link_libraries(satopia-server PRIVATE enet bcrypt)
if(NOT WIN32)
  find_package(Threads REQUIRED)
  target_link_libraries(satopia-server PRIVATE Threads::Threads)
endif()
if(ANDROID)
  # Android NDK: binary dijalankan dari dalam APK (lihat README bagian NDK)
  target_link_libraries(satopia-server PRIVATE log)
endif()
