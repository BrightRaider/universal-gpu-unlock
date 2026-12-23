/* SPDX-License-Identifier: GPL-2.0-only */
/* Universal GPU profile definitions (AD102/GA102). A matched profile is not hardware qualification. */
#include "profile.h"
#include "checks.h"
#include "diag_decode.h"
#include "sha256.h"
#include "compat/compat.h"
#include "port.h"
#include "vendor/gfw_eval.h"

/* The board PROM is mirrored into BAR0 at this offset. */
#define GU_PROM_BAR0_OFFSET 0x300000U
#define GU_PROM_BYTES 1048576U

static const GU_ARCH_ASSETS GuAssetsAda = {
  "Ada",
  L"\\GA102-ASSETS\\gsp_ga10x.bin",
  {
    {L"\\AD102-ASSETS\\booter_load_ad102.bin", "gpu-unlock/610.43.03/booter_load_ad102.bin", "6ee05b20e1dc244c08c052f36ef28469b8d09f4955d1fe33e48a179e11a7fd49", 57672},
    {L"\\AD102-ASSETS\\v67-ad102-610.43.03-four-plm.bin", "gpu-unlock/610.43.03/v67-ad102-610.43.03-four-plm.bin", "44c36b2d6b3424e53e18f3e55db85c833655de071ce66ce42749588a4a7dc8cb", 64000},
    {L"\\AD102-ASSETS\\gsp_ga10x.bin", "gpu-unlock/610.43.03/gsp_ga10x.bin", "572373620a37418f24dc16b5031c39338778c3257e48e8408de9a57291b24f3a", 84277400},
    {L"\\AD102-ASSETS\\gsp_boot_ad102.bin", "gpu-unlock/610.43.03/gsp_boot_ad102.bin", "45d6335a8185d6ff13e8d1484cea73f68d3d13aa1c19dc080ed1c3482dd5bac0", 36864},
    {L"\\AD102-ASSETS\\gsp_boot_desc_ad102.bin", "gpu-unlock/610.43.03/gsp_boot_desc_ad102.bin", "83f8f3f1f5f9496e0ea8fc7103c2beb64d0b6de2f5ffe725f13514de5a95fa42", 84},
    {NULL, NULL, NULL, 0}
  }
};

static const GU_ARCH_ASSETS GuAssetsAmpere = {
  "Ampere",
  L"\\AD102-ASSETS\\gsp_ga10x.bin",
  {
    {L"\\GA102-ASSETS\\booter_load_ga102.bin", "gpu-unlock/610.43.03/booter_load_ga102.bin", "056cbc064a888f80717726c54d7f64fcd68044d123870c95a74f37f4975dcaa4", 61256},
    {L"\\GA102-ASSETS\\v67-ga102-610.43.03.bin", "gpu-unlock/610.43.03/v67-ga102-610.43.03.bin", "2a0aa1f86d0b6afff5214d641d87d46dc98ef06ed908ff05d0ddbad5ffb7e197", 64000},
    {L"\\GA102-ASSETS\\gsp_ga10x.bin", "gpu-unlock/610.43.03/gsp_ga10x.bin", "572373620a37418f24dc16b5031c39338778c3257e48e8408de9a57291b24f3a", 84277400},
    {L"\\GA102-ASSETS\\gsp_boot_ga102.bin", "gpu-unlock/610.43.03/gsp_boot_ga102.bin", "3df651acb174fd5f5561a1996965b192f50c5d763168446ed0d4ead19d895768", 24576},
    {L"\\GA102-ASSETS\\gsp_boot_desc_ga102.bin", "gpu-unlock/610.43.03/gsp_boot_desc_ga102.bin", "cc5a3fc1f4c47f2fe107b1b68f0176d8a448e6dec84b575e5560ccef5262bf15", 84},
    {NULL, NULL, NULL, 0}
  }
};

static const GU_ARCH_ASSETS GuAssetsTuring = {
  "Turing",
  NULL,
  {
    {L"\\TU102-ASSETS\\booter_load_tu102.bin", "gpu-unlock/610.43.03/booter_load_tu102.bin", "51507de61777cf46f3703a084cdfa896c21f6bc0c8af8f245bd09b2e9c49bf54", 59224},
    {L"\\TU102-ASSETS\\v67-tu102-610.43.03.bin", "gpu-unlock/610.43.03/v67-tu102-610.43.03.bin", "b0ec90294d1de3c67e024631c0a11000f281470d76eed806fc24c66b7fd1ef41", 64000},
    {L"\\TU102-ASSETS\\gsp_tu10x.bin", "gpu-unlock/610.43.03/gsp_tu10x.bin", "73065619db9ec921d19fc4e519dd04d91a9199b525eaca9b257b89fb8c5ec52c", 29352832},
    {L"\\TU102-ASSETS\\gsp_boot_tu102.bin", "gpu-unlock/610.43.03/gsp_boot_tu102.bin", "8765694cd38beaa4e2b8b1b83a31fb7aee6cb9d8b7c6bc7a86e6d931a3a056c2", 4096},
    {L"\\TU102-ASSETS\\gsp_boot_desc_tu102.bin", "gpu-unlock/610.43.03/gsp_boot_desc_tu102.bin", "9e7cca2cfdc5ce601b0adba39967850046108df6c2d23fff95578ca3f0ccbe01", 76},
    {L"\\TU102-ASSETS\\sec2_bl_tu102.bin", "gpu-unlock/610.43.03/sec2_bl_tu102.bin", "f21f1cfbb8fffa8067685314367fc4c50f3f84dd99eda7c19db4292d9269b9d9", 768}
  }
};

const GU_ARCH_ASSETS *GuGetArchAssetsFor(BOOLEAN is_ampere, BOOLEAN is_turing) {
  if (is_turing) return &GuAssetsTuring;
  return is_ampere ? &GuAssetsAmpere : &GuAssetsAda;
}

const GU_ARCH_ASSETS *GuGetArchAssets(VOID) {
  return GuGetArchAssetsFor(Gu.is_ampere, Gu.is_turing);
}

BOOLEAN GuAssetsValid(VOID) {
  const GU_ARCH_ASSETS *arch = GuGetArchAssets();
  for (UINTN i = 0; i < GU_ASSET_COUNT; i++) {
    if (!arch->entries[i].name) {
      if (GuAssets[i].name || GuAssets[i].firmware.data || GuAssets[i].firmware.size)
        return FALSE;
      continue;
    }
    if (!GuAssets[i].name || strcmp(GuAssets[i].name, arch->entries[i].name) ||
        GuAssets[i].firmware.size != arch->entries[i].bytes ||
        !GuHashMatches(GuAssets[i].firmware.data, arch->entries[i].bytes, arch->entries[i].hash))
      return FALSE;
  }
  return TRUE;
}
/* Plausibility only: a universal build cannot pin a per-card VBIOS hash. The GPU
 * itself authenticates the signed FWSEC image; this only catches a bad readout.
 * A PCIR device ID that differs from the live card is logged, not refused, since
 * some boards legitimately report another ID in the image. */
BOOLEAN GuPromPlausible(const VOID *Data,UINTN Bytes) {
  const UINT8 *rom=Data;
  if(!rom||Bytes!=GU_PROM_BYTES)return FALSE;
  UINTN pcir=rom[0x18]+((UINTN)rom[0x19]<<8);
  if(pcir+8>Bytes)return FALSE;
  if(rom[pcir]=='P'&&rom[pcir+1]=='C'&&rom[pcir+2]=='I'&&rom[pcir+3]=='R') {
    UINT16 vendor=(UINT16)(rom[pcir+4]+(rom[pcir+5]<<8)),device=(UINT16)(rom[pcir+6]+(rom[pcir+7]<<8));
    if(vendor!=0x10de) {
      GuLog("PROM refused: PCIR vendor=%04x is not NVIDIA\n",(unsigned)vendor);
      return FALSE;
    }
    if(device!=Gu.device_id)GuLog("PROM note: PCIR device=%04x differs from live device=%04x\n",(unsigned)device,(unsigned)Gu.device_id);
  }
  UINT8 hash[32];
  GuSha256(Data,Bytes,hash);
  CHAR8 s[65];
  static const char hex[]="0123456789abcdef";
  for(int i=0;i<32;i++){s[i*2]=hex[(hash[i]>>4)&0xf];s[i*2+1]=hex[hash[i]&0xf];}
  s[64]=0;
  GuLog("PROM actual SHA256: %s\n", s);
  return TRUE;
}
BOOLEAN GuFwsecMatches(const struct gpu_unlock_fwsec *f) {
  if (!f) return FALSE;
  if (Gu.is_turing) {
    return f->desc_version == 2 && f->ucode_id != 0 && f->sig_count >= 1;
  }
  return f->desc_version == 3 && f->ucode_id != 0 && f->sig_count >= 1 &&
         f->sig_bytes == (UINT32)f->sig_count * 384;
}

static BOOLEAN Config(VOID) {
  UINT32 c[64];UINTN s,b,d,f;GU_CAPS caps;
  if(!Gu.pci || !Gu.pci->GetLocation || !Gu.pci->Pci.Read ||
     GuValidateBar0Attributes(Gu.bs, FALSE) != EFI_SUCCESS ||
     EFI_ERROR(Gu.pci->GetLocation(Gu.pci,&s,&b,&d,&f))) {
    GuLog("Config: invalid pci handle, BAR0 window, or location\n");
    return FALSE;
  }
  for(UINTN i=0;i<64;i++) {
    if(EFI_ERROR(GuConfigRead(EfiPciIoWidthUint32,(UINT32)i*4,&c[i]))) {
      GuLog("Config: read failed at word %u\n", (unsigned)i);
      return FALSE;
    }
  }
  if(!GuCheckConfig(c,s,b,d,f,&caps)) {
    GuLog("Config: GuCheckConfig failed (seg=%u bus=%u dev=%u fun=%u)\n", (unsigned)s, (unsigned)b, (unsigned)d, (unsigned)f);
    return FALSE;
  }
  if(!GuIsSupportedPciId(c[0]) || ((c[2]>>16)!=0x0300U && (c[2]>>16)!=0x0302U) || GuExtractBar0Base(c)!=Gu.bar_base) {
    GuLog("Config: mismatch c0=0x%x c2=0x%x c4=0x%x c5=0x%x bar_base=0x%llx\n", c[0], c[2], c[4], c[5], (unsigned long long)Gu.bar_base);
    return FALSE;
  }
  if(!(caps.pm==Gu.pm_cap && caps.pcie==Gu.pcie_cap && caps.pcie_version==Gu.pcie_version && caps.msi==Gu.msi_cap && caps.msix==Gu.msix_cap)) {
    GuLog("Config: caps mismatch: pm=%u/%u pcie=%u/%u pcie_ver=%u/%u msi=%u/%u msix=%u/%u\n",
          caps.pm, Gu.pm_cap, caps.pcie, Gu.pcie_cap, caps.pcie_version, Gu.pcie_version,
          caps.msi, Gu.msi_cap, caps.msix, Gu.msix_cap);
    return FALSE;
  }
  GuLog("Config: OK\n");
  return TRUE;
}
static BOOLEAN Registers(UINT32 *Ss0,UINT32 *Ss1) {
  UINT32 pmc = GuRead32(0);
  if (Gu.fault || pmc == 0xffffffff || (pmc & 0xffff0000) == 0xbadf0000) {
    GuLog("Registers: BAR0 PMC read failed (0x%x)\n", pmc);
    return FALSE;
  }
  UINT32 wpr2_hi = GuRead32(0x1fa828);
  if (Gu.fault || (wpr2_hi >> 4) != 0) {
    GuLog("Registers: WPR2 already active (hi=0x%x), cold reboot required\n", wpr2_hi);
    return FALSE;
  }
  if (Gu.is_turing) {
    UINT32 arch = (pmc >> 24) & 0x0fU;
    UINT32 plm = GuRead32(GU_TU_FEAT_PLM_OFFSET);
    *Ss0 = GuRead32(GU_TU_FEAT_SS0_OFFSET);
    *Ss1 = GuRead32(GU_TU_FEAT_SS1_OFFSET);
    UINT32 readout = GuRead32(GU_TU_FEAT_READOUT_OFFSET);
    CHAR8 plm_dec[48], ss0_dec[64], ss1_dec[24];
    GuLog("Turing FEAT: PLM=0x%x [%s], SS0=0x%x [%s], SS1=0x%x [%s], READOUT=0x%x (fault=%u)\n",
          plm, GuPlmDecode(plm, plm_dec, sizeof(plm_dec)),
          *Ss0, GuRateSelectorDecode(*Ss0, 1, ss0_dec, sizeof(ss0_dec)),
          *Ss1, GuRateSelectorDecode(*Ss1, 0, ss1_dec, sizeof(ss1_dec)),
          readout, (unsigned)Gu.fault);
    if (arch != 0x06U) {
      GuLog("Registers: Turing PMC architecture mismatch (expected arch 0x06, got pmc=0x%x)\n", pmc);
      return FALSE;
    }
    if (Gu.fault || *Ss0 == 0xffffffffU || (*Ss0 & 0xffff0000U) == 0xbadf0000U ||
        *Ss1 == 0xffffffffU || (*Ss1 & 0xffff0000U) == 0xbadf0000U ||
        (plm & 0xffff0000U) == 0xbadf0000U || (readout & 0xffff0000U) == 0xbadf0000U) {
      GuLog("Registers: Turing FEAT registers inaccessible\n");
      return FALSE;
    }
    if (*Ss0 == 0x88888888U && (*Ss1 & 0xfU) == 0x8U && readout == 0U && plm == 0xffffffffU) {
      GuLog("Registers: Turing GPU is already unlocked in silicon (SS0=0x88888888, SS1=0x%x, PLM=0xffffffff)\n", *Ss1);
      Gu.already_unlocked = TRUE;
      return !Gu.fault;
    }
    if (*Ss0 == 0x88888888U) {
      GuLog("Registers: Turing SS0 already set in partial state (SS0=0x%x, SS1=0x%x, PLM=0x%x)\n", *Ss0, *Ss1, plm);
      return FALSE;
    }
    GuLog("Registers: Turing cold state verified (PMC=0x%x, arch=0x%02x, WPR2_HI=0x%x, PLM=0x%x, SS0=0x%x, SS1=0x%x)\n",
          pmc, arch, wpr2_hi, plm, *Ss0, *Ss1);
    return !Gu.fault;
  }
  *Ss0=GuRead32(0x82381c);*Ss1=GuRead32(0x823820);
  {
    CHAR8 ss0_dec[64], ss1_dec[24];
    GuLog("Selectors: SS0=0x%x [%s], SS1=0x%x [%s] (fault=%u)\n",
          *Ss0, GuRateSelectorDecode(*Ss0, 1, ss0_dec, sizeof(ss0_dec)),
          *Ss1, GuRateSelectorDecode(*Ss1, 0, ss1_dec, sizeof(ss1_dec)),
          (unsigned)Gu.fault);
  }
  if (*Ss0 == 0x88888888U && (*Ss1 & 0xfU) == 0x8U) {
    GuLog("Registers: GPU is already unlocked in silicon (SS0=0x88888888, SS1=0x%x)\n", *Ss1);
    Gu.already_unlocked = TRUE;
    return !Gu.fault;
  }
  if(*Ss0==0xffffffff || (*Ss0&0xffff0000)==0xbadf0000 || *Ss0==0x88888888 || (*Ss1 > 7)) {
    GuLog("Selectors invalid: SS0=0x%x, SS1=0x%x (expected SS1 <= 7)\n", *Ss0, *Ss1);
    return FALSE;
  }
  GuLog("Registers: cold state verified (PMC=0x%x, SS0=0x%x, SS1=%u)\n", pmc, *Ss0, *Ss1);
  return !Gu.fault;
}
BOOLEAN GuColdEntry(VOID) {
  UINT32 ss0,ss1;
  return !Gu.started && !Gu.fault && !Gu.retained && Config() &&
    Registers(&ss0,&ss1) && GuEntrySelectorsMatch(ss0,ss1);
}
static UINT8 *StagedVbiosEfiPayload = NULL;
static GU_VBIOS_EFI_IMAGE StagedVbiosEfiInfo;
static BOOLEAN StagedVbiosEfiValid = FALSE;
/* The display GPU is prepared first and reconnected last, so its image must survive the other GPUs. */
static EFI_HANDLE StagedVbiosEfiOwner = NULL;

VOID GuReleaseStagedVbiosEfiImage(VOID) {
  if (StagedVbiosEfiPayload && Gu.bs && Gu.bs->FreePool) {
    (VOID)Gu.bs->FreePool(StagedVbiosEfiPayload);
  }
  StagedVbiosEfiPayload = NULL;
  memset(&StagedVbiosEfiInfo, 0, sizeof(StagedVbiosEfiInfo));
  StagedVbiosEfiValid = FALSE;
  StagedVbiosEfiOwner = NULL;
}

/* FALSE if another GPU of this run has staged its image. */
static BOOLEAN ReleaseOwnVbiosEfiImage(VOID) {
  if (StagedVbiosEfiValid && StagedVbiosEfiOwner != Gu.handle) return FALSE;
  GuReleaseStagedVbiosEfiImage();
  return TRUE;
}

BOOLEAN GuGetStagedVbiosEfiImage(const UINT8 **payload, UINTN *bytes,
                                 UINT16 *machine_type, BOOLEAN *compressed) {
  if (!StagedVbiosEfiValid || !StagedVbiosEfiPayload || !StagedVbiosEfiInfo.payload_bytes)
    return FALSE;
  if (payload) *payload = StagedVbiosEfiPayload;
  if (bytes) *bytes = StagedVbiosEfiInfo.payload_bytes;
  if (machine_type) *machine_type = StagedVbiosEfiInfo.machine_type;
  if (compressed) *compressed = StagedVbiosEfiInfo.compressed;
  return TRUE;
}

static VOID StageVbiosEfiImage(const UINT8 *prom, UINTN prom_len) {
  GU_VBIOS_EFI_IMAGE info;
  if (!ReleaseOwnVbiosEfiImage()) return;
  if (!prom || !Gu.bs || !Gu.bs->AllocatePool)
    return;
  if (!GuFindVbiosEfiOptionRom(prom, prom_len, &info))
    return;
  if (!info.payload_bytes || info.payload_bytes > 512U * 1024U)
    return;
  VOID *copy = NULL;
  if (Gu.bs->AllocatePool(EfiBootServicesData, info.payload_bytes, &copy) != EFI_SUCCESS || !copy)
    return;
  memcpy(copy, prom + info.payload_offset, info.payload_bytes);
  StagedVbiosEfiPayload = (UINT8 *)copy;
  StagedVbiosEfiInfo = info;
  StagedVbiosEfiValid = TRUE;
  StagedVbiosEfiOwner = Gu.handle;
  GuLog("VBIOS EFI GOP staged: pos=%#x rom_bytes=%zu payload=%zu machine=%#x compressed=%u\n",
        (unsigned)info.rom_offset, (size_t)info.rom_bytes,
        (size_t)info.payload_bytes, (unsigned)info.machine_type,
        (unsigned)info.compressed);
}

/* Copies the PROM out of BAR0 and checks it. Returns the copy (caller frees it)
 * or NULL if it cannot be allocated. */
static VOID *ReadAndCheckProm(BOOLEAN *prom_ok, int *fwsec_res, BOOLEAN *fwsec_match,
                              struct gpu_unlock_fwsec *fw) {
  VOID *prom = GuAlloc(GU_PROM_BYTES);
  if (!prom) return NULL;
  GuCopyFromIo(prom, (VOID *)(UINTN)(Gu.bar_base + GU_PROM_BAR0_OFFSET), GU_PROM_BYTES);
  *prom_ok = GuPromPlausible(prom, GU_PROM_BYTES);
  *fwsec_res = gpu_unlock_vbios_fwsec(prom, GU_PROM_BYTES, fw);
  *fwsec_match = (*fwsec_res == 0) && GuFwsecMatches(fw);
  return prom;
}

EFI_STATUS GuPrepare(VOID) {
  UINT32 ss0,ss1,after0,after1;VOID *prom=NULL;struct gpu_unlock_fwsec fw;
  BOOLEAN prom_ok = FALSE, fwsec_match = FALSE;
  int fwsec_res = 0;
  (VOID)ReleaseOwnVbiosEfiImage();
  GuLog("GuPrepare: start\n");
  if(Gu.started || Gu.fault || Gu.retained || Gu.allocations || Gu.profile_verified || Gu.prom_checked) {
    GuLog("GuPrepare: state invalid (started=%u fault=%u retained=%u alloc=%p prof=%u prom=%u)\n",
          Gu.started, Gu.fault, Gu.retained, (void *)Gu.allocations, Gu.profile_verified, Gu.prom_checked);
    return EFI_NOT_READY;
  }
  if(!Config()) {
    GuLog("GuPrepare: Config() returned FALSE\n");
    return EFI_NOT_READY;
  }
  if(!Registers(&ss0,&ss1)) {
    GuLog("GuPrepare: Registers() returned FALSE\n");
    return EFI_NOT_READY;
  }
  if(!GuAssetsValid()) {
    GuLog("GuPrepare: Assets invalid\n");
    return EFI_CRC_ERROR;
  }
  prom = ReadAndCheckProm(&prom_ok, &fwsec_res, &fwsec_match, &fw);
  if(!prom) {
    GuLog("GuPrepare: PROM alloc failed\n");
    return EFI_OUT_OF_RESOURCES;
  }
  BOOLEAN cfg2 = Config();
  BOOLEAN reg2 = Registers(&after0,&after1);
  BOOLEAN valid = !Gu.fault && prom_ok && fwsec_match && cfg2 && reg2 && ss0==after0 && ss1==after1;
  GuLog("GuPrepare: prom_ok=%u fwsec_res=%d fwsec_match=%u cfg2=%u reg2=%u ss0_stable=%u\n",
        prom_ok, fwsec_res, fwsec_match, cfg2, reg2, (ss0==after0 && ss1==after1));
  if(valid) StageVbiosEfiImage((const UINT8 *)prom, GU_PROM_BYTES);
  GuFree(prom);
  if(!valid) return EFI_COMPROMISED_DATA;
  Gu.prom_checked=TRUE;
  if (Gu.already_unlocked) {
    Gu.profile_verified = TRUE;
    GuLog("GuPrepare: GPU is already unlocked, profile verified for handover\n");
    return EFI_SUCCESS;
  }
  if(!GuLatchEntrySelectors(ss0,ss1)) {
    Gu.prom_checked=FALSE;
    (VOID)ReleaseOwnVbiosEfiImage();
    GuLog("GuPrepare: GuLatchEntrySelectors failed\n");
    return EFI_NOT_READY;
  }
  Gu.profile_verified=TRUE;
  GuLogAdaTopologySummary();
  GuLog("GuPrepare: SUCCESS\n");
  return EFI_SUCCESS;
}

/* Legacy compatibility wrappers for vendor/ code */
BOOLEAN GuAd104AssetsValid(VOID) { return GuAssetsValid(); }
BOOLEAN GuAd104PromPlausible(const VOID *rom, UINTN sz) { return GuPromPlausible(rom, sz); }
BOOLEAN GuAd104FwsecMatches(const struct gpu_unlock_fwsec *fw) { return GuFwsecMatches(fw); }
BOOLEAN GuAd104ColdEntry(VOID) { return GuColdEntry(); }

/* Reads one BAR0 register for a diagnostic log line. Unlike GuRead32 it never sets
 * Gu.fault: GuLogAdaTopologySummary runs inside GuPrepare, and a failed log read must
 * not make GuPrepare's caller abort the unlock. */
static BOOLEAN DiagRead32(UINT32 offset, UINT32 *value) {
  *value = 0xffffffffU;
  if (Gu.fault || !Gu.pci || !Gu.pci->Mem.Read || !GuBarWindowReady(FALSE) || (offset & 3U) ||
      (UINT64)offset + 4U > Gu.bar_size)
    return FALSE;
  return !EFI_ERROR(Gu.pci->Mem.Read(Gu.pci, EfiPciIoWidthUint32, 0, offset, 1, value));
}

/* Read-only log of the Ada floorsweeping/topology registers. Never changes Gu.fault. */
VOID GuLogAdaTopologySummary(VOID) {
  static const UINT32 offsets[] = {
    0x00820c1cU, /* GPC_DIS */
    0x00820d38U, /* FBP_DIS */
    0x00022450U, /* LTC/FBP config */
    0x00820c24U, /* NVDEC */
    0x00820d68U, /* NVENC */
    0x00820e34U, /* OFA */
    0x00820c38U, /* TPC0 */
    0x00820dbcU, /* PES0 */
    0x00822880U, /* ROP0 */
    0x00820d70U, /* LTC0 */
  };
  UINT32 v[sizeof(offsets) / sizeof(offsets[0])];
  UINT32 pmc;
  UINTN i;

  if (Gu.is_turing || Gu.is_ampere) return;
  if (GuValidateBar0Attributes(Gu.bs, FALSE) != EFI_SUCCESS) return;
  if (!DiagRead32(0, &pmc) || (pmc & 0xffff0000U) == 0xbadf0000U) return;
  if (((pmc >> 24) & 0x0fU) != 0x09U) return; /* Ada Lovelace only */

  for (i = 0; i < sizeof(offsets) / sizeof(offsets[0]); i++)
    (VOID)DiagRead32(offsets[i], &v[i]); /* a failed read logs 0xffffffff */
  GuLog("Ada Topology Readout (read-only): GPC_DIS=%#x FBP_DIS=%#x LTC/FBP=%u NVDEC=%#x NVENC=%#x OFA=%#x TPC0=%#x PES0=%#x ROP0=%#x LTC0=%#x\n",
        (unsigned)v[0], (unsigned)v[1], (unsigned)(v[2] & 0x1fU),
        (unsigned)v[3], (unsigned)v[4], (unsigned)v[5],
        (unsigned)v[6], (unsigned)v[7], (unsigned)v[8], (unsigned)v[9]);
}

EFI_STATUS GuDiagnosticScan(VOID) {
  UINT32 ss0 = 0, ss1 = 0;
  struct gpu_unlock_fwsec fw;
  BOOLEAN prom_ok = FALSE, fwsec_match = FALSE;
  int fwsec_res = 0;

  GuLog("DiagnosticScan: start\n");
  if (!Config()) {
    GuLog("DiagnosticScan: refused (invalid PCI config or BAR0 window)\n");
    return EFI_UNSUPPORTED;
  }
  (VOID)Registers(&ss0, &ss1);

  VOID *prom = ReadAndCheckProm(&prom_ok, &fwsec_res, &fwsec_match, &fw);
  if (!prom) {
    GuLog("DiagnosticScan: PROM alloc failed\n");
    return EFI_OUT_OF_RESOURCES;
  }
  GuLog("DiagnosticScan: prom_ok=%u fwsec_res=%d fwsec_match=%u\n",
        prom_ok, fwsec_res, fwsec_match);
  GuFree(prom);
  GuLogAdaTopologySummary();
  return EFI_SUCCESS;
}

BOOLEAN GuIsUnlocked(VOID) {
  if (GuValidateBar0Attributes(Gu.bs, FALSE) != EFI_SUCCESS) return FALSE;
  UINT32 pmc = GuRead32(0);
  if (Gu.fault || pmc == 0xffffffff || (pmc & 0xffff0000) == 0xbadf0000) return FALSE;
  if (Gu.is_turing) {
    if (((pmc >> 24) & 0x0fU) != 0x06U) return FALSE;
    UINT32 ss0 = GuRead32(GU_TU_FEAT_SS0_OFFSET);
    UINT32 ss1 = GuRead32(GU_TU_FEAT_SS1_OFFSET);
    UINT32 readout = GuRead32(GU_TU_FEAT_READOUT_OFFSET);
    UINT32 plm = GuRead32(GU_TU_FEAT_PLM_OFFSET);
    return (!Gu.fault && ss0 == 0x88888888U && (ss1 & 0xfU) == 0x8U &&
            readout == 0U && plm == 0xffffffffU);
  }
  UINT32 ss0 = GuRead32(0x82381c);
  UINT32 ss1 = GuRead32(0x823820);
  return (!Gu.fault && ss0 == 0x88888888U && (ss1 & 0xfU) == 0x8U);
}

