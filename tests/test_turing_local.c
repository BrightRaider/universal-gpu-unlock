/* SPDX-License-Identifier: GPL-2.0-only */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

typedef uint8_t  UINT8;
typedef uint16_t UINT16;
typedef uint32_t UINT32;
typedef int      BOOLEAN;
#define TRUE  1
#define FALSE 0

#include "../src/gpu_device_ids.h"
#include "../src/diag_decode.h"

#define GU_DEV_MATCH(id) (dev == (id)) ||

static inline BOOLEAN GuIsAdaDeviceId(UINT16 dev) {
  return (GU_ADA_DEVICE_IDS(GU_DEV_MATCH) FALSE);
}
static inline BOOLEAN GuIsAmpereDeviceId(UINT16 dev) {
  return (GU_AMPERE_DEVICE_IDS(GU_DEV_MATCH) FALSE);
}
static inline BOOLEAN GuIsTuringDeviceId(UINT16 dev) {
  return (GU_TURING_DEVICE_IDS(GU_DEV_MATCH) FALSE);
}
static inline BOOLEAN GuIsSupportedDeviceId(UINT16 dev) {
  return GuIsAdaDeviceId(dev) || GuIsAmpereDeviceId(dev) || GuIsTuringDeviceId(dev);
}
static inline BOOLEAN GuIsSupportedPciId(UINT32 id) {
  if ((id & 0xffffU) != 0x10deU) return FALSE;
  return GuIsSupportedDeviceId((UINT16)(id >> 16));
}

#define CHECK(cond, msg) \
  do { \
    if (!(cond)) { \
      fprintf(stderr, "FAIL: %s (line %d)\n", msg, __LINE__); \
      return 1; \
    } \
  } while (0)

static long CheckFileSize(const char *rel_path) {
  char full_path[512];
  const char *repo_env = getenv("GU_REPO_ROOT");
  if (repo_env) {
    snprintf(full_path, sizeof(full_path), "%s/%s", repo_env, rel_path);
    FILE *f = fopen(full_path, "rb");
    if (f) {
      fseek(f, 0, SEEK_END);
      long sz = ftell(f);
      fclose(f);
      return sz;
    }
  }
  FILE *f = fopen(rel_path, "rb");
  if (!f) return -1;
  fseek(f, 0, SEEK_END);
  long sz = ftell(f);
  fclose(f);
  return sz;
}

int main(void) {
  printf("=== Turing (TU102/TU104/TU106) Local Architecture & Asset Test ===\n");

  /* 1. Device ID Identification Tests */
  printf("[1] Testing Turing Device IDs...\n");
  CHECK(GuIsTuringDeviceId(0x1e04U), "RTX 2080 Ti (1e04) must match Turing");
  CHECK(GuIsTuringDeviceId(0x1e07U), "RTX 2080 Ti OEM (1e07) must match Turing");
  CHECK(GuIsTuringDeviceId(0x1e02U), "TITAN RTX (1e02) must match Turing");
  CHECK(GuIsTuringDeviceId(0x1e81U), "RTX 2080 SUPER (1e81) must match Turing");
  CHECK(GuIsTuringDeviceId(0x1e82U), "RTX 2080 (1e82) must match Turing");
  CHECK(GuIsTuringDeviceId(0x1e84U), "RTX 2070 SUPER (1e84) must match Turing");
  CHECK(GuIsTuringDeviceId(0x1e91U), "RTX 2070 SUPER Mobile / Max-Q (1e91) must match Turing");
  CHECK(!GuIsAdaDeviceId(0x1e91U) && !GuIsAmpereDeviceId(0x1e91U), "RTX 2070 SUPER Mobile (1e91) must not match Ada/Ampere");
  CHECK(GuIsTuringDeviceId(0x1e89U), "RTX 2060 TU104 (1e89) must match Turing");
  CHECK(GuIsTuringDeviceId(0x1f02U), "RTX 2070 (1f02) must match Turing");
  CHECK(GuIsTuringDeviceId(0x1f06U), "RTX 2060 SUPER (1f06) must match Turing");
  CHECK(GuIsTuringDeviceId(0x1f08U), "RTX 2060 (1f08) must match Turing");
  CHECK(GuIsTuringDeviceId(0x1f11U), "RTX 2060 Mobile (1f11) must match Turing");
  CHECK(!GuIsAdaDeviceId(0x1f11U) && !GuIsAmpereDeviceId(0x1f11U), "RTX 2060 Mobile (1f11) must not match Ada/Ampere");
  CHECK(GuIsTuringDeviceId(0x1f15U), "RTX 2060 Mobile / Max-Q (1f15) must match Turing");
  CHECK(GuIsTuringDeviceId(0x1f0bU), "CMP 40HX (1f0b) must match Turing");

  /* Non-Turing negative tests */
  CHECK(!GuIsTuringDeviceId(0x2684U), "RTX 4090 must NOT match Turing");
  CHECK(!GuIsTuringDeviceId(0x2206U), "RTX 3080 must NOT match Turing");
  CHECK(!GuIsTuringDeviceId(0x1234U), "Unknown device must NOT match Turing");

  /* New desktop & mobile Ampere device ID tests */
  CHECK(GuIsAmpereDeviceId(0x2420U), "RTX 3080 Ti Laptop GA103M (2420) must match Ampere");
  CHECK(!GuIsAdaDeviceId(0x2420U) && !GuIsTuringDeviceId(0x2420U), "RTX 3080 Ti Laptop (2420) must not match Ada/Turing");
  CHECK(GuIsAmpereDeviceId(0x2460U), "RTX 3080 Ti Laptop GA103M (2460) must match Ampere");
  CHECK(!GuIsAdaDeviceId(0x2460U) && !GuIsTuringDeviceId(0x2460U), "RTX 3080 Ti Laptop (2460) must not match Ada/Turing");
  CHECK(GuIsAmpereDeviceId(0x249cU), "RTX 3080 Laptop GA104 (249c) must match Ampere");
  CHECK(GuIsAmpereDeviceId(0x24dcU), "RTX 3080 Laptop GA104 (24dc) must match Ampere");
  CHECK(GuIsAmpereDeviceId(0x249dU), "RTX 3070 Laptop GA104 (249d) must match Ampere");
  CHECK(GuIsAmpereDeviceId(0x2544U), "RTX 3060 Desktop GA106 (2544) must match Ampere");
  CHECK(GuIsAmpereDeviceId(0x2584U), "RTX 3050 6GB Desktop GA107 (2584) must match Ampere");
  CHECK(GuIsAmpereDeviceId(0x25a0U), "RTX 3050 Ti Laptop GA107 (25a0) must match Ampere");
  CHECK(GuIsAmpereDeviceId(0x25e0U), "RTX 3050 Ti Laptop GA107M (25e0) must match Ampere");
  CHECK(!GuIsAdaDeviceId(0x25e0U) && !GuIsTuringDeviceId(0x25e0U), "RTX 3050 Ti Laptop (25e0) must not match Ada/Turing");
  CHECK(GuIsAmpereDeviceId(0x25a2U), "RTX 3050 4GB Laptop GA107 (25a2) must match Ampere");
  CHECK(GuIsAmpereDeviceId(0x25a5U), "RTX 3050 Laptop GA107 (25a5) must match Ampere");
  CHECK(GuIsAmpereDeviceId(0x25e2U), "RTX 3050 Laptop GA107 (25e2) must match Ampere");
  CHECK(GuIsAmpereDeviceId(0x25ecU), "RTX 3050 6GB Laptop (25ec) must match Ampere");
  CHECK(GuIsAmpereDeviceId(0x25adU), "RTX 2050 Mobile / Laptop GA107 (25ad) must match Ampere");
  CHECK(GuIsAmpereDeviceId(0x220dU) && GuIsSupportedPciId(0x220d10deU), "CMP 90HX GA102 (220d) must match Ampere");
  CHECK(!GuIsSupportedPciId(0x218910deU), "CMP 30HX (2189) has no tensor cores");
  CHECK(GuIsAmpereDeviceId(0x25a9U) && GuIsSupportedPciId(0x25a910deU), "RTX 2050 Laptop GA107 (25a9) must match Ampere");
  CHECK(GuIsAmpereDeviceId(0x25acU) && GuIsSupportedPciId(0x25ac10deU), "RTX 3050 6GB Laptop (25ac) must match Ampere");
  CHECK(!GuIsAdaDeviceId(0x25adU) && !GuIsTuringDeviceId(0x25adU), "RTX 2050 Mobile / Laptop (25ad) must not match Ada/Turing");
  CHECK(GuIsAmpereDeviceId(0x25edU), "RTX 2050 Mobile (25ed) must match Ampere");
  CHECK(GuIsAmpereDeviceId(0x2560U), "RTX 3060 FrankenCard (2560) must match Ampere");

  /* Ada Desktop & Laptop device ID tests */
  CHECK(GuIsAdaDeviceId(0x2689U), "RTX 4070 Ti SUPER AD102 (2689) must match Ada");
  CHECK(!GuIsAmpereDeviceId(0x2689U) && !GuIsTuringDeviceId(0x2689U), "RTX 4070 Ti SUPER (2689) must not match Ampere/Turing");
  CHECK(GuIsAdaDeviceId(0x2788U), "RTX 4060 Ti AD104 (2788) must match Ada");
  CHECK(GuIsAdaDeviceId(0x2709U), "RTX 4070 AD103 (2709) must match Ada");
  CHECK(!GuIsAmpereDeviceId(0x2709U) && !GuIsTuringDeviceId(0x2709U), "RTX 4070 (2709) must not match Ampere/Turing");
  CHECK(!GuIsAmpereDeviceId(0x2788U) && !GuIsTuringDeviceId(0x2788U), "RTX 4060 Ti AD104 (2788) must not match Ampere/Turing");
  CHECK(GuIsAdaDeviceId(0x2808U), "RTX 4060 AD106 (2808) must match Ada");
  CHECK(!GuIsAmpereDeviceId(0x2808U) && !GuIsTuringDeviceId(0x2808U), "RTX 4060 AD106 (2808) must not match Ampere/Turing");
  CHECK(!GuIsAdaDeviceId(0x24dcU) && !GuIsTuringDeviceId(0x24dcU), "RTX 3080 Laptop (24dc) must not match Ada/Turing");
  CHECK(!GuIsAdaDeviceId(0x25e2U) && !GuIsTuringDeviceId(0x25e2U), "RTX 3050 Laptop (25e2) must not match Ada/Turing");
  CHECK(GuIsAdaDeviceId(0x2717U), "RTX 4090 Laptop (2717) must match Ada");
  CHECK(GuIsAdaDeviceId(0x2757U), "RTX 4090 Laptop (2757) must match Ada");
  CHECK(GuIsAdaDeviceId(0x27a0U), "RTX 4080 Laptop (27a0) must match Ada");
  CHECK(GuIsAdaDeviceId(0x27e0U), "RTX 4080 Laptop (27e0) must match Ada");
  CHECK(GuIsAdaDeviceId(0x2820U), "RTX 4070 Laptop (2820) must match Ada");
  CHECK(GuIsAdaDeviceId(0x2822U), "RTX 3050 A Laptop (AD106M) must match Ada");
  CHECK(!GuIsAmpereDeviceId(0x2822U) && !GuIsTuringDeviceId(0x2822U), "3050 A is not Ampere/Turing");
  CHECK(GuIsAdaDeviceId(0x2860U), "RTX 4070 Laptop (2860) must match Ada");
  CHECK(GuIsAdaDeviceId(0x28a0U), "RTX 4060 Laptop (28a0) must match Ada");
  CHECK(GuIsAdaDeviceId(0x28e0U), "RTX 4060 Laptop (28e0) must match Ada");
  CHECK(GuIsAdaDeviceId(0x28a1U), "RTX 4050 Laptop / Max-Q AD107 (28a1) must match Ada");
  CHECK(!GuIsAmpereDeviceId(0x28a1U) && !GuIsTuringDeviceId(0x28a1U), "RTX 4050 Laptop (28a1) must not match Ampere/Turing");
  CHECK(GuIsAdaDeviceId(0x28e1U), "RTX 4050 Laptop / Max-Q AD107M (28e1) must match Ada");
  CHECK(!GuIsAmpereDeviceId(0x28e1U) && !GuIsTuringDeviceId(0x28e1U), "RTX 4050 Laptop (28e1) must not match Ampere/Turing");

  /* GTX 16xx (TU116/TU117) and RTX 50xx Blackwell must stay excluded */
  CHECK(!GuIsTuringDeviceId(0x21c4U) && !GuIsSupportedDeviceId(0x21c4U), "GTX 1660 SUPER TU116 (21c4) must stay excluded");
  CHECK(!GuIsTuringDeviceId(0x1f82U) && !GuIsSupportedDeviceId(0x1f82U), "GTX 1650 TU117 (1f82) must stay excluded");
  CHECK(!GuIsTuringDeviceId(0x1f83U) && !GuIsSupportedDeviceId(0x1f83U), "GTX 1630 TU117 (1f83) must stay excluded");
  CHECK(!GuIsAdaDeviceId(0x2d04U) && !GuIsSupportedDeviceId(0x2d04U) && !GuIsSupportedPciId(0x2d0410deU), "RTX 50 Blackwell GB206 (2d04) must stay excluded");

  /* Full PCI ID matching */
  CHECK(GuIsSupportedPciId(0x1e0410deU), "RTX 2080 Ti 0x1e0410de must be supported");
  CHECK(GuIsSupportedPciId(0x1e9110deU), "RTX 2070 SUPER Mobile / Max-Q 0x1e9110de must be supported");
  CHECK(GuIsSupportedPciId(0x1e8910deU), "RTX 2060 TU104 0x1e8910de must be supported");
  CHECK(GuIsSupportedPciId(0x1f1110deU), "RTX 2060 Mobile 0x1f1110de must be supported");
  CHECK(GuIsSupportedPciId(0x1f1510deU), "RTX 2060 Mobile / Max-Q 0x1f1510de must be supported");
  CHECK(GuIsSupportedPciId(0x1f0b10deU), "CMP 40HX 0x1f0b10de must be supported");
  CHECK(GuIsSupportedPciId(0x268410deU), "RTX 4090 0x268410de must be supported");
  CHECK(GuIsSupportedPciId(0x268910deU), "RTX 4070 Ti SUPER AD102 0x268910de must be supported");
  CHECK(GuIsSupportedPciId(0x270910deU), "RTX 4070 AD103 0x270910de must be supported");
  CHECK(GuIsSupportedPciId(0x271710deU), "RTX 4090 Laptop 0x271710de must be supported");
  CHECK(GuIsSupportedPciId(0x275710deU), "RTX 4090 Laptop 0x275710de must be supported");
  CHECK(GuIsSupportedPciId(0x27a010deU), "RTX 4080 Laptop 0x27a010de must be supported");
  CHECK(GuIsSupportedPciId(0x27e010deU), "RTX 4080 Laptop 0x27e010de must be supported");
  CHECK(GuIsSupportedPciId(0x282010deU), "RTX 4070 Laptop 0x282010de must be supported");
  CHECK(GuIsSupportedPciId(0x282210deU), "RTX 3050 A Laptop must be recognized");
  CHECK(GuIsAmpereDeviceId(0x24c9U) && GuIsSupportedPciId(0x24c910deU), "RTX 3060 Ti GDDR6X (GA104) must match Ampere");
  CHECK(GuIsSupportedPciId(0x28e010deU), "RTX 4060 Laptop 0x28e010de must be supported");
  CHECK(GuIsSupportedPciId(0x280310deU), "RTX 4060 Ti 8GB 0x280310de must be supported");
  CHECK(GuIsSupportedPciId(0x278810deU), "RTX 4060 Ti AD104 0x278810de must be supported");
  CHECK(GuIsSupportedPciId(0x280510deU), "RTX 4060 Ti 16GB 0x280510de must be supported");
  CHECK(GuIsSupportedPciId(0x280810deU), "RTX 4060 AD106 0x280810de must be supported");
  CHECK(GuIsSupportedPciId(0x288210deU), "RTX 4060 Desktop 0x288210de must be supported");
  CHECK(GuIsSupportedPciId(0x220610deU), "RTX 3080 0x220610de must be supported");
  CHECK(GuIsSupportedPciId(0x242010deU), "RTX 3080 Ti Laptop GA103M 0x242010de must be supported");
  CHECK(GuIsSupportedPciId(0x246010deU), "RTX 3080 Ti Laptop GA103M 0x246010de must be supported");
  CHECK(GuIsSupportedPciId(0x28e110deU), "RTX 4050 Laptop AD107M 0x28e110de must be supported");
  CHECK(GuIsSupportedPciId(0x249c10deU), "RTX 3080 Laptop GA104 0x249c10de must be supported");
  CHECK(GuIsSupportedPciId(0x24dc10deU), "RTX 3080 Laptop GA104 0x24dc10de must be supported");
  CHECK(GuIsSupportedPciId(0x249d10deU), "RTX 3070 Laptop GA104 0x249d10de must be supported");
  CHECK(GuIsSupportedPciId(0x254410deU), "RTX 3060 Desktop GA106 0x254410de must be supported");
  CHECK(GuIsSupportedPciId(0x258410deU), "RTX 3050 6GB Desktop GA107 0x258410de must be supported");
  CHECK(GuIsSupportedPciId(0x25a010deU), "RTX 3050 Ti Laptop GA107 0x25a010de must be supported");
  CHECK(GuIsSupportedPciId(0x25a210deU), "RTX 3050 4GB Laptop GA107 0x25a210de must be supported");
  CHECK(GuIsSupportedPciId(0x25a510deU), "RTX 3050 Laptop GA107 0x25a510de must be supported");
  CHECK(GuIsSupportedPciId(0x25e210deU), "RTX 3050 Laptop GA107 0x25e210de must be supported");
  CHECK(GuIsSupportedPciId(0x25ec10deU), "RTX 3050 Laptop 0x25ec10de must be supported");
  CHECK(GuIsSupportedPciId(0x25ad10deU), "RTX 2050 Mobile / Laptop 0x25ad10de must be supported");
  CHECK(GuIsSupportedPciId(0x25ed10deU), "RTX 2050 Mobile 0x25ed10de must be supported");
  CHECK(GuIsSupportedPciId(0x256010deU), "RTX 3060 FrankenCard 0x256010de must be supported");
  CHECK(!GuIsSupportedPciId(0x1e041002U), "Non-NVIDIA vendor must be rejected");

  /* 1b. PLM & Rate Selector Decode Tests */
  printf("[1b] Testing PLM & Rate-Selector decoders...\n");
  {
    char pbuf[48], sbuf[64];
    CHECK(strcmp(GuPlmDecode(0xffffffffU, pbuf, sizeof(pbuf)), "OPEN(R:L0-3 W:L0-3)") == 0, "PLM ff decode");
    CHECK(strcmp(GuPlmDecode(0xffffff8fU, pbuf, sizeof(pbuf)), "STOCK-LOCK(R:L0-3 W:L3)") == 0, "PLM 8f decode");
    CHECK(strcmp(GuPlmDecode(0xffffffefU, pbuf, sizeof(pbuf)), "RELOCK-L0(R:L0-3 W:L1,L2,L3)") == 0, "PLM ef decode");
    CHECK(strcmp(GuPlmDecode(0xffffffcfU, pbuf, sizeof(pbuf)), "DEEP-LOCK(R:L0-3 W:L2,L3)") == 0, "PLM cf decode");
    CHECK(strcmp(GuPlmDecode(0x0004cb8fU, pbuf, sizeof(pbuf)), "L0-LOCKED(R:L0-3 W:L3)") == 0, "PLM wpr_cfg decode");
    CHECK(strcmp(GuPlmDecode(0xbadf5040U, pbuf, sizeof(pbuf)), "badf-pri") == 0, "PLM badf decode");

    CHECK(strcmp(GuRateSelectorDecode(0x88888888U, 1, sbuf, sizeof(sbuf)), "8/8 ovr:1x") == 0, "SS0 unlock decode");
    CHECK(strcmp(GuRateSelectorDecode(0x00000000U, 1, sbuf, sizeof(sbuf)), "0/8 fuse-def") == 0, "SS0 default decode");
    CHECK(strcmp(GuRateSelectorDecode(0x89ab014cU, 1, sbuf, sizeof(sbuf)), "1x 1/2 1/4 1/8 def def* def* oos") == 0, "SS0 mixed nibble decode");
    CHECK(strcmp(GuRateSelectorDecode(0x00000008U, 0, sbuf, sizeof(sbuf)), "ovr:1x") == 0, "SS1 unlock decode");
    CHECK(strcmp(GuRateSelectorDecode(0x00000009U, 0, sbuf, sizeof(sbuf)), "ovr:1/2") == 0, "SS1 half decode");
    CHECK(strcmp(GuRateSelectorDecode(0x0000000aU, 0, sbuf, sizeof(sbuf)), "ovr:1/4") == 0, "SS1 quarter decode");
    CHECK(strcmp(GuRateSelectorDecode(0x0000000bU, 0, sbuf, sizeof(sbuf)), "ovr:1/8") == 0, "SS1 eighth decode");
    CHECK(strcmp(GuRateSelectorDecode(0x00000000U, 0, sbuf, sizeof(sbuf)), "fuse:def") == 0, "SS1 default decode");
    CHECK(strcmp(GuRateSelectorDecode(0xbadf5040U, 1, sbuf, sizeof(sbuf)), "badf-pri") == 0, "SS0 badf decode");
  }

  /* 2. TU102 Asset Verification */
  printf("[2] Verifying assets/TU102-ASSETS directory and payload files...\n");
  long sz_booter = CheckFileSize("assets/TU102-ASSETS/booter_load_tu102.bin");
  long sz_desc   = CheckFileSize("assets/TU102-ASSETS/gsp_boot_desc_tu102.bin");
  long sz_boot   = CheckFileSize("assets/TU102-ASSETS/gsp_boot_tu102.bin");
  long sz_v67    = CheckFileSize("assets/TU102-ASSETS/v67-tu102-610.43.03.bin");
  long sz_gsp    = CheckFileSize("assets/TU102-ASSETS/gsp_tu10x.bin");
  long sz_sec2bl = CheckFileSize("assets/TU102-ASSETS/sec2_bl_tu102.bin");

  CHECK(sz_booter == 59224L, "booter_load_tu102.bin must be exactly 59224 bytes (16B SIG_PROD)");
  CHECK(sz_desc == 76L,      "gsp_boot_desc_tu102.bin must be exactly 76 bytes");
  CHECK(sz_boot == 4096L,    "gsp_boot_tu102.bin must be exactly 4096 bytes");
  CHECK(sz_v67 == 64000L,    "v67-tu102-610.43.03.bin must be exactly 64000 bytes");
  CHECK(sz_gsp == 29352832L, "gsp_tu10x.bin must be exactly 29352832 bytes");
  CHECK(sz_sec2bl == 768L,   "sec2_bl_tu102.bin must be exactly 768 bytes");

  printf("  -> booter_load_tu102.bin   : %ld bytes [OK]\n", sz_booter);
  printf("  -> gsp_boot_desc_tu102.bin : %ld bytes [OK]\n", sz_desc);
  printf("  -> gsp_boot_tu102.bin      : %ld bytes [OK]\n", sz_boot);
  printf("  -> v67-tu102-610.43.03.bin : %ld bytes [OK]\n", sz_v67);
  printf("  -> gsp_tu10x.bin           : %ld bytes [OK]\n", sz_gsp);
  printf("  -> sec2_bl_tu102.bin       : %ld bytes [OK]\n", sz_sec2bl);

  printf("=== ALL TURING ARCHITECTURE & ASSET CHECKS PASSED [OK] ===\n");
  return 0;
}
