/* SPDX-License-Identifier: GPL-2.0-only */
#pragma once

#define GU_ADA_DEVICE_IDS(X) \
  X(0x2684U) /* RTX 4090 (AD102) */ \
  X(0x2685U) /* RTX 4090D (AD102) */ \
  X(0x2689U) /* RTX 4070 Ti SUPER (AD102) */ \
  X(0x2702U) /* RTX 4080 SUPER (AD103) */ \
  X(0x2704U) /* RTX 4080 (AD103) */ \
  X(0x2703U) /* RTX 4080 SUPER (AD103) */ \
  X(0x2705U) /* RTX 4070 Ti SUPER (AD103) */ \
  X(0x2709U) /* RTX 4070 (AD103) */ \
  X(0x2717U) /* RTX 4090 Laptop (AD103) */ \
  X(0x2757U) /* RTX 4090 Laptop (AD103) */ \
  X(0x2782U) /* RTX 4070 Ti (AD104) */ \
  X(0x2783U) /* RTX 4070 SUPER (AD104) */ \
  X(0x2786U) /* RTX 4070 (AD104) */ \
  X(0x2788U) /* RTX 4060 Ti (AD104) */ \
  X(0x27a0U) /* RTX 4080 Laptop (AD104) */ \
  X(0x27e0U) /* RTX 4080 Laptop (AD104) */ \
  X(0x2803U) /* RTX 4060 Ti 8GB (AD106) */ \
  X(0x2805U) /* RTX 4060 Ti 16GB (AD106) */ \
  X(0x2807U) /* RTX 4060 Ti Variant (AD106) */ \
  X(0x2808U) /* RTX 4060 (AD106) */ \
  X(0x2820U) /* RTX 4070 Laptop (AD106) */ \
  X(0x2822U) /* RTX 3050 A Laptop (AD106) */ \
  X(0x2860U) /* RTX 4070 Laptop (AD106) */ \
  X(0x2882U) /* RTX 4060 Desktop (AD107) */ \
  X(0x28a0U) /* RTX 4060 Laptop (AD107) */ \
  X(0x28e0U) /* RTX 4060 Laptop (AD107) */ \
  X(0x28a1U) /* RTX 4050 Laptop / Max-Q (AD107) */ \
  X(0x28e1U) /* RTX 4050 Laptop / Max-Q (AD107M) */

#define GU_AMPERE_DEVICE_IDS(X) \
  X(0x2203U) /* RTX 3090 Ti (GA102) */ \
  X(0x2204U) /* RTX 3090 (GA102) */ \
  X(0x2205U) /* RTX 3080 Ti OEM (GA102) */ \
  X(0x2206U) /* RTX 3080 10GB (GA102) */ \
  X(0x2208U) /* RTX 3080 Ti (GA102) */ \
  X(0x220aU) /* RTX 3080 10GB (GA102) */ \
  X(0x220bU) /* RTX 3080 (GA102) */ \
  X(0x2216U) /* RTX 3080 12GB (GA102) */ \
  X(0x2414U) /* RTX 3080 (GA103) */ \
  X(0x2207U) /* RTX 3070 Ti (GA102) */ \
  X(0x220dU) /* CMP 90HX (GA102) */ \
  X(0x2482U) /* RTX 3070 Ti (GA104) */ \
  X(0x2484U) /* RTX 3070 (GA104) */ \
  X(0x2486U) /* RTX 3060 Ti (GA104) */ \
  X(0x2487U) X(0x2488U) X(0x2489U) /* RTX 3060 Ti (GA104) */ \
  X(0x24c9U) /* RTX 3060 Ti GDDR6X (GA104) */ \
  X(0x2420U) X(0x2460U) /* RTX 3080 Ti Laptop (GA103M) */ \
  X(0x249cU) X(0x24dcU) /* RTX 3080 Laptop (GA104) */ \
  X(0x24a0U) /* RTX 3070 Ti Laptop (GA104M) */ \
  X(0x24e0U) /* RTX 3070 Ti Laptop (GA104M) */ \
  X(0x249dU) /* RTX 3070 Laptop (GA104) */ \
  X(0x24ddU) /* RTX 3070 Laptop / Max-Q (GA104M) */ \
  X(0x2501U) /* RTX 3050 OEM (GA106) */ \
  X(0x2503U) X(0x2504U) X(0x2507U) X(0x2508U) X(0x2544U) /* RTX 3060 (GA106) */ \
  X(0x2582U) /* RTX 3050 8GB (GA106) */ \
  X(0x2520U) /* RTX 3060 Mobile (GA106) */ \
  X(0x2560U) /* RTX 3060 Mobile / Desktop-FrankenCard (GA106) */ \
  X(0x2584U) /* RTX 3050 6GB (GA107) */ \
  X(0x25a0U) X(0x25e0U) /* RTX 3050 Ti Laptop (GA107) */ \
  X(0x25a2U) X(0x25a5U) X(0x25e2U) /* RTX 3050 Laptop (GA107) */ \
  X(0x25acU) X(0x25ecU) /* RTX 3050 6GB Laptop (GA107) */ \
  X(0x25a9U) X(0x25adU) X(0x25edU) /* RTX 2050 Mobile / Laptop (GA107) */

#define GU_TURING_DEVICE_IDS(X) \
  X(0x1e04U) X(0x1e07U) X(0x1e02U) /* RTX 2080 Ti, TITAN RTX (TU102) */ \
  X(0x1e09U)                       /* CMP 50HX */ \
  X(0x1e30U) X(0x1e35U)             /* Quadro RTX 6000, 8000 */ \
  X(0x1e81U) X(0x1e82U) X(0x1e87U) /* RTX 2080 SUPER, RTX 2080 (TU104) */ \
  X(0x1e84U) X(0x1e89U) X(0x1eb0U) X(0x1eb1U) /* RTX 2070 SUPER, RTX 2060 (TU104), Quadro RTX 5000/4000 */ \
  X(0x1e90U) X(0x1ed0U)             /* RTX 2080 Mobile / Max-Q (TU104M) */ \
  X(0x1e91U)                       /* RTX 2070 SUPER Mobile / Max-Q (TU104M) */ \
  X(0x1f10U) X(0x1f14U) X(0x1f50U) /* RTX 2070 Mobile / Max-Q (TU106M) */ \
  X(0x1f02U) X(0x1f07U) X(0x1f06U) /* RTX 2070, 2060 SUPER (TU106) */ \
  X(0x1f0bU)                       /* CMP 40HX (TU106) */ \
  X(0x1f47U) X(0x1f03U) X(0x1f08U) X(0x1f11U) X(0x1f12U) X(0x1f15U) X(0x1f36U) X(0x1f51U) /* RTX 2060 / Mobile / Max-Q (TU106) */
