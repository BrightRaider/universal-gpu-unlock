/* SPDX-License-Identifier: GPL-2.0-only */
/*
 * MSVC host end-to-end verification of the Turing (TU10x) unlock path:
 *  1) Parses Issue #31's exact 60-byte Turing vDesc v2 FWSEC descriptor and
 *     verifies V3 FRTS patching without any OOB pkc_off copy.
 *  2) Loads and SHA-256 validates all 6 pinned TU102-ASSETS files from disk
 *     (including the 59,224-byte 16-byte-sig booter_load_tu102.bin, the
 *     64,000-byte TU102 V67 payload, and the 768-byte sec2_bl_tu102.bin).
 *  3) Executes GuPrepare() + gpu_unlock_610_load_shared() + gpu_unlock_610_unlock()
 *     end-to-end on mock 0x1e04 BAR0, asserting:
 *       - 0 reads/writes to Ampere/Ada 0x823804/18/1c/20
 *       - PIO DMEM/IMEM transfer of sec2_bl_tu102.bin (tag 0xfd00) on GSP
 *       - WPR2 setup + GSP reset -> SEC2 PIO IMEM/DMEM -> TU_FEAT_PLM == ~0
 *       - Single-use selector writes to 0x409664 (SS0) and 0x40966c (SS1)
 *       - Readback verify on 0x409668 (READOUT == 0) & WPR2_HI == 0
 *       - ZERO post-unlock PCIe FLR (Gu.flrs == 0) + GuIsUnlocked() == TRUE
 *       - Clean DMA unwind (Gu.dma_count == 0, Gu.allocations == NULL, !Gu.retained)
 */
#define GU_S3_HOST_TEST 1
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>

#undef NULL
#undef EPROTO
#undef EBADMSG
#undef EOPNOTSUPP
#undef ETIMEDOUT
#undef EOVERFLOW
#undef EALREADY

#include "../src/vendor/unlock_610.c"

static int g_failures = 0;
static unsigned int g_checks = 0;
#define CHECK(cond, msg) do { \
	g_checks++; \
	if (!(cond)) { \
		fprintf(stderr, "FAIL line %d: %s\n", __LINE__, (msg)); \
		g_failures++; \
	} \
} while (0)

VOID GuLog(const char *Format, ...) {
	if (!getenv("GU_TEST_VERBOSE")) return;
	va_list ap;
	va_start(ap, Format);
	vprintf(Format, ap);
	va_end(ap);
}

BOOLEAN GuFindVbiosEfiOptionRom(const UINT8 *rom, UINTN length, GU_VBIOS_EFI_IMAGE *out) {
	(void)rom;
	(void)length;
	(void)out;
	return FALSE;
}

/* Mock backing stores */
static UINT8 g_prom[1048576];
static UINT32 g_cfg[64];
static UINT32 g_tu_plm = 0xffffff8fU;
static UINT32 g_tu_ss0 = 0x0U;
static UINT32 g_tu_ss1 = 0x2U;
static UINT32 g_tu_readout = 0x1U;
static UINT32 g_mmu_plm = 0x1U;
static UINT32 g_wpr_lo = 0x0U;
static UINT32 g_wpr_hi = 0x0U;
static UINT32 g_gsp_eng = 0x0U, g_gsp_cpuctl = 0x10U, g_gsp_bootvec = 0x0U, g_gsp_dmactl = 0x0U;
static UINT32 g_gsp_fbif_ctl = 0x0U, g_gsp_trans4 = 0x0U, g_gsp_mb0 = 0x0U, g_gsp_mb1 = 0x0U;
static UINT32 g_gsp_imemc = 0x0U, g_gsp_dmemc = 0x0U;
static UINT32 g_sec_eng = 0x0U, g_sec_cpuctl = 0x10U, g_sec_bootvec = 0x0U, g_sec_dmactl = 0x0U;
static UINT32 g_sec_fbif_ctl = 0x0U, g_sec_trans0 = 0x0U, g_sec_mb0 = 0x0U, g_sec_mb1 = 0x0U;
static UINT32 g_sec_imemc = 0x0U, g_sec_dmemc = 0x0U;
static UINT32 g_sw_scratch6 = 0x12081000U;
static UINT32 g_gsp_trans2 = 0x4U;
static UINT32 g_sec_trans1 = 0x110U, g_sec_trans2 = 0x110U;
static UINT8 g_gsp_imem[16384];
static UINT8 g_gsp_dmem[16384];
static UINT8 g_sec_imem[65536];
static UINT8 g_sec_dmem[65536];
static UINT32 g_gsp_dmem_writes = 0, g_gsp_imem_writes = 0;
static UINT32 g_sec_dmem_writes = 0, g_sec_imem_writes = 0;
static UINT32 g_bad_ampere_feat = 0;
static UINT32 g_flr_writes = 0;
static UINT32 g_sec_eng_resets = 0;
static BOOLEAN g_flr_resets_feat = FALSE;
static UINT64 g_next_dma_iova = 0x40000000ULL;

static void write_le16(UINT8 *p, UINT16 v) {
	p[0] = (UINT8)v;
	p[1] = (UINT8)(v >> 8);
}

static void write_le32(UINT8 *p, UINT32 v) {
	p[0] = (UINT8)v;
	p[1] = (UINT8)(v >> 8);
	p[2] = (UINT8)(v >> 16);
	p[3] = (UINT8)(v >> 24);
}

/* Build a synthetic 1 MiB PROM containing Issue #31's exact 60-byte Turing vDesc v2 */
static void init_mock_turing_prom(void) {
	static const UINT8 issue31_vdesc_v2[60] = {
		0x01, 0x02, 0x3c, 0x00, 0x20, 0x9c, 0x00, 0x00,
		0x20, 0x9c, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
		0xe0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
		0x00, 0x98, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
		0x00, 0x04, 0x00, 0x00, 0x00, 0x94, 0x00, 0x00,
		0x00, 0x98, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
		0x20, 0x04, 0x00, 0x00, 0x00, 0x98, 0x00, 0x00,
		0x28, 0x66, 0x00, 0x00
	};
	memset(g_prom, 0, sizeof(g_prom));

	/* ROM Image 0: 0xAA55 header (512 bytes, non-last, PCIR type 0) */
	g_prom[0] = 0x55; g_prom[1] = 0xaa;
	write_le16(g_prom + 0x18, 0x40);
	memcpy(g_prom + 0x40, "PCIR", 4);
	write_le16(g_prom + 0x44, 0x10de);
	write_le16(g_prom + 0x46, 0x1e04);
	write_le16(g_prom + 0x4a, 0x18);
	write_le16(g_prom + 0x50, 1); /* 512 bytes */
	g_prom[0x54] = 0x00;
	g_prom[0x55] = 0x80; /* last image */

	/* BIT header at 0x200: 12-byte header + 1x 8-byte token (0x70, ver 2) */
	g_prom[0x200] = 0xff; g_prom[0x201] = 0xb8;
	memcpy(g_prom + 0x202, "BIT\0", 4);
	g_prom[0x208] = 12; /* header size */
	g_prom[0x209] = 8;  /* token stride */
	g_prom[0x20a] = 1;  /* token count */
	UINT8 sum = 0;
	for (int i = 0; i < 11; i++) sum = (UINT8)(sum + g_prom[0x200 + i]);
	g_prom[0x20b] = (UINT8)(0 - sum);

	/* BIT token at 0x20c -> falcon ucode table ptr at 0x300 */
	g_prom[0x20c] = 0x70;
	g_prom[0x20d] = 2;
	write_le16(g_prom + 0x20e, 4);
	write_le32(g_prom + 0x210, 0x300);

	/* Ucode table at 0x400, pointed to by 0x300 */
	write_le32(g_prom + 0x300, 0x400);
	g_prom[0x400] = 1; /* version */
	g_prom[0x401] = 6; /* header size */
	g_prom[0x402] = 6; /* entry size */
	g_prom[0x403] = 1; /* entries */
	g_prom[0x406] = 0x85; /* FWSEC entry */
	write_le32(g_prom + 0x408, 0x1000); /* vDesc v2 offset */

	/* Copy exact 60-byte Issue #31 vDesc v2 to 0x1000 */
	memcpy(g_prom + 0x1000, issue31_vdesc_v2, sizeof(issue31_vdesc_v2));

	/* FWSEC image starts at 0x103c; DMEM starts at image + 0x9800 = 0xa83c */
	UINT8 *dmem = g_prom + 0x103c + 0x9800;
	/* Interface header at dmem + 0xe0 */
	dmem[0xe0] = 1; dmem[0xe1] = 4; dmem[0xe2] = 8; dmem[0xe3] = 2;
	write_le32(dmem + 0xe4, 1); write_le32(dmem + 0xe8, 0x100);
	write_le32(dmem + 0xec, 4); write_le32(dmem + 0xf0, 0x140);
	/* V3 mapper at dmem + 0x140 -> command at 0x200 (len 64) */
	write_le16(dmem + 0x144, 3);
	write_le16(dmem + 0x146, 64);
	write_le32(dmem + 0x148, 0x200);
	write_le32(dmem + 0x14c, 64);
}

static UINT8 *load_repo_asset(const char *rel_path, UINTN expected_size) {
	char full_path[512];
	const char *repo_env = getenv("GU_REPO_ROOT");
	FILE *f = NULL;
	if (repo_env) {
		snprintf(full_path, sizeof(full_path), "%s/%s", repo_env, rel_path);
		f = fopen(full_path, "rb");
	}
	if (!f) f = fopen(rel_path, "rb");
	if (!f) return NULL;
	fseek(f, 0, SEEK_END);
	long sz = ftell(f);
	fseek(f, 0, SEEK_SET);
	if (sz <= 0 || (expected_size && (UINTN)sz != expected_size)) {
		fclose(f);
		return NULL;
	}
	UINT8 *buf = (UINT8 *)malloc((size_t)sz);
	if (!buf || fread(buf, 1, (size_t)sz, f) != (size_t)sz) {
		free(buf);
		fclose(f);
		return NULL;
	}
	fclose(f);
	return buf;
}

/* Mock EFI BootServices and PciIo */
static EFI_STATUS EFIAPI MockAllocPool(EFI_MEMORY_TYPE Type, UINTN Size, VOID **Buf) {
	(void)Type;
	*Buf = calloc(1, Size);
	return *Buf ? EFI_SUCCESS : EFI_OUT_OF_RESOURCES;
}
static EFI_STATUS EFIAPI MockFreePool(VOID *Buf) { free(Buf); return EFI_SUCCESS; }
static EFI_STATUS EFIAPI MockStall(UINTN us) { (void)us; return EFI_SUCCESS; }

static EFI_STATUS EFIAPI MockGetLocation(EFI_PCI_IO_PROTOCOL *T, UINTN *S, UINTN *B, UINTN *D, UINTN *F) {
	(void)T; *S = 0; *B = 1; *D = 0; *F = 0; return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockPciRead(EFI_PCI_IO_PROTOCOL *T, EFI_PCI_IO_PROTOCOL_WIDTH W, UINT32 Off, UINTN Cnt, VOID *Buf) {
	(void)T;
	if (Off + Cnt * (1ULL << W) > 256) return EFI_INVALID_PARAMETER;
	const UINT8 *src = (const UINT8 *)g_cfg + Off;
	memcpy(Buf, src, Cnt * (1ULL << W));
	return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockPciWrite(EFI_PCI_IO_PROTOCOL *T, EFI_PCI_IO_PROTOCOL_WIDTH W, UINT32 Off, UINTN Cnt, VOID *Buf) {
	(void)T;
	if (Off + Cnt * (1ULL << W) > 256) return EFI_INVALID_PARAMETER;
	UINT8 *dst = (UINT8 *)g_cfg + Off;
	memcpy(dst, Buf, Cnt * (1ULL << W));
	if (Off == 0x80 && ((*(const UINT16 *)Buf) & 0x8000U)) {
		g_flr_writes++;
		*(UINT16 *)dst &= (UINT16)~0x8000U;
		if (g_flr_resets_feat) {
			g_tu_plm = 0xffffff8fU;
			g_tu_ss0 = 0x0U;
			g_tu_ss1 = 0x2U;
			g_tu_readout = 0x1U;
		}
	}
	return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockAttributes(EFI_PCI_IO_PROTOCOL *T, EFI_PCI_IO_PROTOCOL_ATTRIBUTE_OPERATION Op, UINT64 Attrs, UINT64 *Res) {
	(void)T;
	UINT64 cur = EFI_PCI_IO_ATTRIBUTE_MEMORY | ((g_cfg[1] & 4U) ? EFI_PCI_IO_ATTRIBUTE_BUS_MASTER : 0ULL);
	if (Op == EfiPciIoAttributeOperationSupported && Res) {
		*Res = EFI_PCI_IO_ATTRIBUTE_MEMORY | EFI_PCI_IO_ATTRIBUTE_BUS_MASTER;
		return EFI_SUCCESS;
	}
	if (Op == EfiPciIoAttributeOperationGet && Res) {
		*Res = cur;
		return EFI_SUCCESS;
	}
	if (Op == EfiPciIoAttributeOperationEnable) {
		if (Attrs & EFI_PCI_IO_ATTRIBUTE_BUS_MASTER) g_cfg[1] |= 4U;
		return EFI_SUCCESS;
	}
	if (Op == EfiPciIoAttributeOperationDisable) {
		if (Attrs & EFI_PCI_IO_ATTRIBUTE_BUS_MASTER) g_cfg[1] &= ~4U;
		return EFI_SUCCESS;
	}
	return EFI_UNSUPPORTED;
}

static EFI_STATUS EFIAPI MockGetBarAttributes(EFI_PCI_IO_PROTOCOL *T, UINT8 Bar, UINT64 *Sup, VOID **Res) {
	(void)T;
	if (Bar != 0 || !Res) return EFI_INVALID_PARAMETER;
	if (Sup) *Sup = 0;
	EFI_ACPI_ADDRESS_SPACE_DESCRIPTOR *d = (EFI_ACPI_ADDRESS_SPACE_DESCRIPTOR *)calloc(1, sizeof(*d));
	d->Desc = 0x8a; d->Len = 43; d->ResType = 0;
	d->AddrRangeMin = Gu.bar_base; d->AddrRangeMax = Gu.bar_base + 0xffffffULL; d->AddrLen = 0x1000000ULL;
	*Res = d;
	return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockAllocBuf(EFI_PCI_IO_PROTOCOL *T, EFI_ALLOCATE_TYPE Type, EFI_MEMORY_TYPE Mem, UINTN Pages, VOID **Host, UINT64 Attr) {
	(void)T; (void)Type; (void)Mem; (void)Attr;
	*Host = calloc(Pages, 4096);
	return *Host ? EFI_SUCCESS : EFI_OUT_OF_RESOURCES;
}
static EFI_STATUS EFIAPI MockFreeBuf(EFI_PCI_IO_PROTOCOL *T, UINTN Pages, VOID *Host) {
	(void)T; (void)Pages; free(Host); return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI MockMap(EFI_PCI_IO_PROTOCOL *T, EFI_PCI_IO_PROTOCOL_OPERATION Op, VOID *Host, UINTN *Bytes, UINT64 *Dma, VOID **Mapping) {
	(void)T; (void)Op; (void)Host;
	UINT64 aligned = (g_next_dma_iova + 4095ULL) & ~4095ULL;
	g_next_dma_iova = aligned + ((*Bytes + 4095ULL) & ~4095ULL);
	*Dma = aligned;
	*Mapping = (VOID *)(UINTN)0x1234U;
	return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI MockUnmap(EFI_PCI_IO_PROTOCOL *T, VOID *Mapping) { (void)T; (void)Mapping; return EFI_SUCCESS; }
static EFI_STATUS EFIAPI MockFlush(EFI_PCI_IO_PROTOCOL *T) { (void)T; return EFI_SUCCESS; }

static EFI_STATUS EFIAPI MockMemRead(EFI_PCI_IO_PROTOCOL *T, EFI_PCI_IO_PROTOCOL_WIDTH W, UINT8 Bar, UINT64 Off, UINTN Cnt, VOID *Buf) {
	(void)T;
	if (Bar != 0 || !Buf) return EFI_INVALID_PARAMETER;
	if (Off >= 0x300000ULL && Off + Cnt * (1ULL << W) <= 0x400000ULL) {
		memcpy(Buf, g_prom + (Off - 0x300000ULL), Cnt * (1ULL << W));
		return EFI_SUCCESS;
	}
	if (W != EfiPciIoWidthUint32 || Cnt != 1) return EFI_INVALID_PARAMETER;
	UINT32 off = (UINT32)Off;
	UINT32 v = 0U;
	if (off == GU_FEAT_PLM_OFFSET || off == GU_FEAT_SS0_OFFSET ||
	    off == GU_FEAT_SS1_OFFSET || off == GU_FEAT_READOUT_1_OFFSET) {
		g_bad_ampere_feat++;
		*(UINT32 *)Buf = 0xbadf5040U;
		return EFI_SUCCESS;
	}
	switch (off) {
	case 0x00000000U: v = 0x162000a1U; break; /* TU102 arch=0x06 */
	case 0x00100ce0U: v = 0x000002c0U; break; /* 11264 MiB fallback */
	case 0x001183a4U: v = 11264U; break;
	case 0x00118128U: v = 0xffffff8fU; break; /* GFW PLM: level0 readable */
	case 0x00118234U: v = 0x000003ffU; break; /* GFW boot complete (0xff) */
	case 0x001180f8U: v = 0x00000000U; break; /* clean boot state */
	case 0x001fa7c8U: v = g_mmu_plm; break;
	case 0x001fa824U: v = g_wpr_lo; break;
	case 0x001fa828U: v = g_wpr_hi; break;
	case 0x00625f04U: v = 0x00000001U; break;
	case GU_TU_FEAT_PLM_OFFSET: v = g_tu_plm; break;
	case GU_TU_FEAT_SS0_OFFSET: v = g_tu_ss0; break;
	case GU_TU_FEAT_READOUT_OFFSET: v = g_tu_readout; break;
	case GU_TU_FEAT_SS1_OFFSET: v = g_tu_ss1; break;
	case GSP_BASE + 0x0f4U: v = 0x80000000U; break;
	case GSP_BASE + 0x100U: v = g_gsp_cpuctl; break;
	case GSP_BASE + 0x108U: v = 0x00000040U; break; /* 64 IMEM blocks */
	case GSP_BASE + 0x10cU: v = g_gsp_dmactl; break;
	case GSP_BASE + 0x3c0U: v = g_gsp_eng; break;
	case 0x001418U: v = g_sw_scratch6; break;
	case GSP_FBIF + 0x08U: v = g_gsp_trans2; break;
	case GSP_FBIF + 0x10U: v = g_gsp_trans4; break;
	case GSP_FBIF + 0x24U: v = g_gsp_fbif_ctl; break;
	case SEC2_BASE + 0x040U: v = g_sec_mb0; break;
	case SEC2_BASE + 0x044U: v = g_sec_mb1; break;
	case SEC2_BASE + 0x0f4U: v = 0x80000000U; break;
	case SEC2_BASE + 0x100U: v = g_sec_cpuctl; break;
	case SEC2_BASE + 0x10cU: v = g_sec_dmactl; break;
	case SEC2_BASE + 0x3c0U: v = g_sec_eng; break;
	case SEC2_FBIF + 0x00U: v = g_sec_trans0; break;
	case SEC2_FBIF + 0x04U: v = g_sec_trans1; break;
	case SEC2_FBIF + 0x08U: v = g_sec_trans2; break;
	case SEC2_FBIF + 0x24U: v = g_sec_fbif_ctl; break;
	default: v = 0U; break;
	}
	*(UINT32 *)Buf = v;
	return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockMemWrite(EFI_PCI_IO_PROTOCOL *T, EFI_PCI_IO_PROTOCOL_WIDTH W, UINT8 Bar, UINT64 Off, UINTN Cnt, VOID *Buf) {
	(void)T;
	if (Bar != 0 || W != EfiPciIoWidthUint32 || Cnt != 1 || !Buf) return EFI_INVALID_PARAMETER;
	UINT32 off = (UINT32)Off;
	UINT32 val = *(const UINT32 *)Buf;
	if (off == GU_FEAT_PLM_OFFSET || off == GU_FEAT_SS0_OFFSET ||
	    off == GU_FEAT_SS1_OFFSET || off == GU_FEAT_READOUT_1_OFFSET) {
		g_bad_ampere_feat++;
		return EFI_SUCCESS;
	}
	switch (off) {
	case GSP_BASE + 0x3c0U: g_gsp_eng = val; break;
	case GSP_BASE + 0x10cU: g_gsp_dmactl = val; break;
	case 0x001418U: g_sw_scratch6 = val; break;
	case GSP_FBIF + 0x08U: g_gsp_trans2 = val; break;
	case GSP_FBIF + 0x10U: g_gsp_trans4 = val; break;
	case GSP_FBIF + 0x24U: g_gsp_fbif_ctl = val; break;
	case GSP_BASE + 0x1c0U: g_gsp_dmemc = val; break;
	case GSP_BASE + 0x1c4U: {
		UINT32 addr = ((g_gsp_dmemc & 0xffcU));
		if (addr + 4U <= sizeof(g_gsp_dmem)) write_le32(g_gsp_dmem + addr, val);
		g_gsp_dmemc = (g_gsp_dmemc & ~0x3fcU) | ((g_gsp_dmemc + 4U) & 0x3fcU);
		g_gsp_dmem_writes++;
		break;
	}
	case GSP_BASE + 0x180U: g_gsp_imemc = val; break;
	case GSP_BASE + 0x184U: {
		UINT32 blk = (g_gsp_imemc >> 8) & 0xffU;
		UINT32 wo = (g_gsp_imemc & 0x3fU) * 4U;
		UINT32 addr = (blk << 8) + wo;
		if (addr + 4U <= sizeof(g_gsp_imem)) write_le32(g_gsp_imem + addr, val);
		g_gsp_imemc = (g_gsp_imemc & ~0x3fcU) | (((g_gsp_imemc & 0xffcU) + 4U) & 0x3fcU);
		g_gsp_imem_writes++;
		break;
	}
	case GSP_BASE + 0x104U: g_gsp_bootvec = val; break;
	case GSP_BASE + 0x040U: g_gsp_mb0 = val; break;
	case GSP_BASE + 0x044U: g_gsp_mb1 = val; break;
	case GSP_BASE + 0x100U:
	case GSP_BASE + 0x130U:
		if (val & 2U) {
			/* Simulate GSP FWSEC-FRTS setting WPR2 when PIO + BOOTVEC=0xfd00 match */
			if (g_gsp_bootvec == 0xfd00U && g_gsp_dmem_writes > 0 && g_gsp_imem_writes == 128U) {
				g_wpr_lo = (UINT32)((0x2bfe00000ULL >> 12) << 4);
				g_wpr_hi = (UINT32)((0x2bfefff00ULL >> 12) << 4);
			}
			g_gsp_cpuctl = 0x10U; /* halted */
		}
		break;

	case SEC2_BASE + 0x3c0U:
		if (!(g_sec_eng & 1U) && (val & 1U)) g_sec_eng_resets++;
		g_sec_eng = val;
		break;
	case SEC2_BASE + 0x10cU: g_sec_dmactl = val; break;
	case SEC2_FBIF + 0x00U: g_sec_trans0 = val; break;
	case SEC2_FBIF + 0x04U: g_sec_trans1 = val; break;
	case SEC2_FBIF + 0x08U: g_sec_trans2 = val; break;
	case SEC2_FBIF + 0x24U: g_sec_fbif_ctl = val; break;
	case SEC2_BASE + 0x1c0U: g_sec_dmemc = val; break;
	case SEC2_BASE + 0x1c4U:
		if (g_sec_dmem_writes < 4U) write_le32(g_sec_dmem + g_sec_dmem_writes * 4U, val);
		g_sec_dmem_writes++;
		break;
	case SEC2_BASE + 0x180U: g_sec_imemc = val; break;
	case SEC2_BASE + 0x184U:
		if (g_sec_imem_writes < 4U) write_le32(g_sec_imem + g_sec_imem_writes * 4U, val);
		g_sec_imem_writes++;
		break;
	case SEC2_BASE + 0x104U: g_sec_bootvec = val; break;
	case SEC2_BASE + 0x040U: g_sec_mb0 = val; break;
	case SEC2_BASE + 0x044U: g_sec_mb1 = val; break;
	case SEC2_BASE + 0x100U:
	case SEC2_BASE + 0x130U:
		if (val & 2U) {
			/* Simulate TU102 V67 clearing WPR2_HI and opening TU_FEAT_PLM */
			if (g_sec_bootvec == 0U && g_sec_imem_writes > 0 && g_sec_dmem_writes > 0 &&
			    g_sec_mb0 != 0U && g_sec_dmactl == 0U && (g_sec_trans0 & 7U) == 5U) {
				g_tu_plm = 0xffffffffU;
				g_wpr_hi = 0U;
				g_sec_mb0 = 0U;
			} else {
				g_sec_mb0 = 0x91U;
			}
			g_sec_cpuctl = 0x10U; /* halted */
		}
		break;

	case 0x001fa824U:
		if (g_mmu_plm & (1U << 4)) g_wpr_lo = val;
		break;
	case GU_TU_FEAT_PLM_OFFSET:
		if (g_tu_plm == 0xffffffffU) g_tu_plm = val;
		break;
	case GU_TU_FEAT_SS0_OFFSET:
		if (g_tu_plm == 0xffffffffU) g_tu_ss0 = val;
		if (g_tu_ss0 == 0x88888888U && g_tu_ss1 == 0x8U) g_tu_readout = 0U;
		else g_tu_readout = 0x400080U;
		break;
	case GU_TU_FEAT_SS1_OFFSET:
		if (g_tu_plm == 0xffffffffU) g_tu_ss1 = val;
		if (g_tu_ss0 == 0x88888888U && g_tu_ss1 == 0x8U) g_tu_readout = 0U;
		else g_tu_readout = 0x400080U;
		break;
	default:
		break;
	}
	return EFI_SUCCESS;
}

static EFI_BOOT_SERVICES g_bs;
static EFI_PCI_IO_PROTOCOL g_pci;

int main(void) {
	printf("=== Turing (TU10x) End-to-End Unlock Path Host Test ===\n");

	init_mock_turing_prom();

	/* 1. Verify VBIOS FWSEC vDesc v2 parser on exact Issue #31 descriptor */
	struct gpu_unlock_fwsec fw;
	int vres = gpu_unlock_vbios_fwsec(g_prom, sizeof(g_prom), &fw);
	CHECK(vres == 0, "gpu_unlock_vbios_fwsec must parse Turing vDesc v2 cleanly");
	CHECK(fw.desc_version == 2, "desc_version must be 2");
	CHECK(fw.image_off == 0x103cU && fw.image_size == 0x9d00U, "FWSEC image range must match");
	CHECK(fw.imem_size == 0x9800U && fw.imem_ns_size == 0x400U && fw.imem_sec_pa == 0x400U && fw.imem_sec_size == 0x9400U,
	      "FWSEC NS/SEC split must match");
	CHECK(fw.data_off == 0x9800U && fw.dmem_size == 0x420U && fw.interface_off == 0xe0U,
	      "FWSEC DMEM & interface offsets must match");
	CHECK(gpu_unlock_fwsec_patch_frts(g_prom + fw.image_off, &fw, 0x2bfe00000ULL) == 0,
	      "FRTS patch must succeed on Turing vDesc v2");

	/* 2. Load real TU102-ASSETS files and verify GuAssetsValid() */
	static const char *names[6] = {
		"gpu-unlock/610.43.03/booter_load_tu102.bin",
		"gpu-unlock/610.43.03/v67-tu102-610.43.03.bin",
		"gpu-unlock/610.43.03/gsp_tu10x.bin",
		"gpu-unlock/610.43.03/gsp_boot_tu102.bin",
		"gpu-unlock/610.43.03/gsp_boot_desc_tu102.bin",
		"gpu-unlock/610.43.03/sec2_bl_tu102.bin"
	};
	static const char *paths[6] = {
		"assets/TU102-ASSETS/booter_load_tu102.bin",
		"assets/TU102-ASSETS/v67-tu102-610.43.03.bin",
		"assets/TU102-ASSETS/gsp_tu10x.bin",
		"assets/TU102-ASSETS/gsp_boot_tu102.bin",
		"assets/TU102-ASSETS/gsp_boot_desc_tu102.bin",
		"assets/TU102-ASSETS/sec2_bl_tu102.bin"
	};
	static const UINTN sizes[6] = { 59224U, 64000U, 29352832U, 4096U, 76U, 768U };

	memset(&g_bs, 0, sizeof(g_bs));
	memset(&g_pci, 0, sizeof(g_pci));
	g_bs.AllocatePool = MockAllocPool;
	g_bs.FreePool = MockFreePool;
	g_bs.Stall = MockStall;

	g_pci.GetLocation = MockGetLocation;
	g_pci.Pci.Read = MockPciRead;
	g_pci.Pci.Write = MockPciWrite;
	g_pci.Attributes = MockAttributes;
	g_pci.GetBarAttributes = MockGetBarAttributes;
	g_pci.AllocateBuffer = MockAllocBuf;
	g_pci.FreeBuffer = MockFreeBuf;
	g_pci.Map = MockMap;
	g_pci.Unmap = MockUnmap;
	g_pci.Flush = MockFlush;
	g_pci.Mem.Read = MockMemRead;
	g_pci.Mem.Write = MockMemWrite;

	GuInit(&g_bs, &g_pci);
	Gu.bar_base = 0xfb000000ULL;
	Gu.bar_size = 0x01000000ULL;
	Gu.device_id = 0x1e04U;
	Gu.is_turing = TRUE;
	Gu.pm_cap = 0x60U;
	Gu.pcie_cap = 0x78U;
	Gu.pcie_version = 2U;

	memset(g_cfg, 0, sizeof(g_cfg));
	g_cfg[0] = 0x1e0410deU;
	g_cfg[1] = 0x00100002U; /* MEM decode enabled, BME off */
	g_cfg[2] = 0x030000a1U;
	g_cfg[4] = (UINT32)Gu.bar_base;
	g_cfg[0x34 / 4] = 0x60U;
	g_cfg[0x60 / 4] = 0x00037801U; /* PM v3 cap -> next 0x78 */
	g_cfg[0x78 / 4] = 0x00020010U; /* PCIe v2 -> next 0 */
	g_cfg[0x7c / 4] = (1U << 28);  /* FLR cap */

	memset(GuAssets, 0, sizeof(GuAssets));
	for (int i = 0; i < GU_ASSET_COUNT; i++) {
		UINT8 *buf = load_repo_asset(paths[i], sizes[i]);
		CHECK(buf != NULL, "TU102 asset must load from repository");
		GuAssets[i].name = names[i];
		GuAssets[i].firmware.data = buf;
		GuAssets[i].firmware.size = sizes[i];
	}
	CHECK(GuAssetsValid(), "All 6 real TU102-ASSETS SHA-256 hashes must pass GuAssetsValid()");
	CHECK(!GuIsUnlocked(), "Cold Turing must NOT report already unlocked");

	/* 3. Prepare + Run full Turing unlock transaction */
	EFI_STATUS prep = GuPrepare();
	CHECK(prep == EFI_SUCCESS, "GuPrepare() must succeed on cold Turing");
	CHECK(!Gu.already_unlocked && Gu.profile_verified && Gu.prom_checked, "Prepare state valid");

	Gu.owned = TRUE;
	Gu.armed = TRUE;
	Gu.display_ok = TRUE;
	Gu.display_check = NULL;
	static BOOLEAN ok_true(VOID);
	extern BOOLEAN (*mock_disp_fn)(VOID);
	(void)mock_disp_fn;
	/* GuTestDisplayOk set below cleanly via helper */
	CHECK(GuFwsecMatches(&fw), "GuFwsecMatches must validate Turing vDesc v2");

	/* Set display_check callback to valid true */
	struct pci_dev pdev;
	UINT64 mask = 0xffffffffffffULL;
	memset(&pdev, 0, sizeof(pdev));
	pdev.vendor = 0x10de;
	pdev.device = 0x1e04;
	pdev.dev.dma_mask = &mask;
	pdev.dev.coherent_dma_mask = 0xfffffffffULL;
	pdev.current_state = PCI_D0;
	pdev.pm_cap = Gu.pm_cap;
	pdev.refs = 1;

	/* Assign display_check safely */
	extern BOOLEAN GuTestDisplayTrue(VOID);
	Gu.display_check = GuTestDisplayTrue;

	struct gpu_unlock_610_shared shared = { 0 };
	CHECK(gpu_unlock_610_load_shared(&pdev, &shared) == 0, "load_shared must succeed");
	int uret = gpu_unlock_610_unlock(&pdev, &shared);
	gpu_unlock_610_release_shared(&shared);
	if (uret) fprintf(stderr, "DEBUG: gpu_unlock_610_unlock returned %d\n", uret);

	CHECK(uret == 0, "gpu_unlock_610_unlock must return 0 on Turing");
	CHECK(g_bad_ampere_feat == 0U, "Turing MUST NEVER read or write 0x8238xx");
	CHECK(g_gsp_imem_writes == 128U, "GSP must receive 512 bytes (128 words) PIO sec2_bl_tu102");
	CHECK(g_gsp_dmem_writes >= 12U, "GSP must receive bldesc via PIO DMEM");
	CHECK(g_sec_imem_writes > 0U && g_sec_dmem_writes > 0U, "SEC2 must be loaded via PIO IMEM/DMEM");
	CHECK(g_tu_plm == 0xffffffffU, "TU_FEAT_PLM (0x409650) must be opened to 0xffffffff");
	CHECK(g_tu_ss0 == 0x88888888U, "TU_FEAT_SS0 (0x409664) must be 0x88888888");
	CHECK(g_tu_ss1 == 0x8U, "TU_FEAT_SS1 (0x40966c) must be 0x8");
	CHECK(g_tu_readout == 0U, "TU_FEAT_READOUT (0x409668) must be 0");
	CHECK(g_wpr_hi == 0U, "WPR2_HI must be cleared back to 0");
	CHECK(g_flr_writes == 0U && Gu.flrs == 0U, "Turing MUST NOT run post-unlock PCIe FLR");
	CHECK(Gu.quiesced && !Gu.retained && Gu.dma_count == 0U && !Gu.allocations,
	      "DMA must unwind cleanly with Gu.quiesced=TRUE");
	CHECK(GuSafeToReturn(), "GuSafeToReturn() must pass");
	CHECK(GuIsUnlocked(), "Post-unlock GuIsUnlocked() must return TRUE on Turing");

	/* 4. Check Ada vs Turing register isolation cleanly */
	Gu.is_turing = FALSE;
	CHECK(!GuIsUnlocked(), "Ada GuIsUnlocked must reject Turing 0x4096xx card cleanly");

#ifdef GU_TURING_S3_PROBE
	/* 5. Test v3.0.3-test.8 Turing bisect modes (1..9). */
	for (int tc = 0; tc < 11; tc++) {
		UINT8 mode = (tc == 0) ? 1U : ((tc == 1 || tc == 2) ? 2U :
			     ((tc == 3 || tc == 4) ? 3U : ((tc == 5) ? 4U :
			     ((tc == 6) ? 5U : ((tc == 7) ? 6U : ((tc == 8) ? 7U : ((tc == 9) ? 8U : 9U)))))));
		BOOLEAN flr_resets = (tc == 2 || tc == 7);
		g_mmu_plm = (tc == 4) ? 0x11U : 0x1U;
		g_sw_scratch6 = 0x12081000U;
		g_gsp_trans2 = 0x4U;
		g_sec_trans1 = 0x110U; g_sec_trans2 = 0x110U;
		g_tu_plm = 0xffffff8fU; g_tu_ss0 = 0x0U; g_tu_ss1 = 0x2U; g_tu_readout = 0x1U;
		g_wpr_lo = 0U; g_wpr_hi = 0U;
		g_gsp_eng = 0U; g_gsp_cpuctl = 0x10U; g_gsp_bootvec = 0U; g_gsp_dmactl = 0U;
		g_gsp_fbif_ctl = 0x190U; g_gsp_trans4 = 0U; g_gsp_mb0 = 0U; g_gsp_mb1 = 0U;
		g_gsp_imemc = 0U; g_gsp_dmemc = 0U; g_gsp_dmem_writes = 0U; g_gsp_imem_writes = 0U;
		g_sec_eng = 0U; g_sec_cpuctl = 0x10U; g_sec_bootvec = 0U; g_sec_dmactl = 0U;
		g_sec_fbif_ctl = 0x110U; g_sec_trans0 = 0x110U; g_sec_mb0 = 0U; g_sec_mb1 = 0U;
		g_sec_imemc = 0U; g_sec_dmemc = 0U; g_sec_dmem_writes = 0U; g_sec_imem_writes = 0U;
		g_bad_ampere_feat = 0U; g_flr_writes = 0U; g_sec_eng_resets = 0U;
		g_flr_resets_feat = flr_resets;

		GuInit(&g_bs, &g_pci);
		Gu.bar_base = 0xfb000000ULL;
		Gu.bar_size = 0x01000000ULL;
		Gu.device_id = 0x1e04U;
		Gu.is_turing = TRUE;
		Gu.turing_diag_mode = mode;
		Gu.pm_cap = 0x60U;
		Gu.pcie_cap = 0x78U;
		Gu.pcie_version = 2U;
		Gu.display_check = GuTestDisplayTrue;
		g_cfg[1] = 0x00100002U;
		g_cfg[0x80 / 4] = 0U;

		CHECK(GuPrepare() == EFI_SUCCESS, "diag GuPrepare must succeed");
		Gu.owned = TRUE; Gu.armed = TRUE; Gu.display_ok = TRUE;
		memset(&shared, 0, sizeof(shared));
		CHECK(gpu_unlock_610_load_shared(&pdev, &shared) == 0, "diag load_shared must succeed");
		uret = gpu_unlock_610_unlock(&pdev, &shared);
		gpu_unlock_610_release_shared(&shared);
		CHECK(uret == 0, "diag gpu_unlock_610_unlock must return 0");
		CHECK(g_bad_ampere_feat == 0U, "diag Turing must never touch 0x8238xx");
		if (mode == 1U || mode == 2U || mode == 6U || mode == 7U || mode == 8U || mode == 9U)
			CHECK(g_sec_eng_resets >= 2U, "diag mode 1/2/6/7/8/9 must run post-unlock hold_sec2_reset");
		CHECK(Gu.quiesced && !Gu.retained && Gu.dma_count == 0U && !Gu.allocations && GuSafeToReturn(),
		      "diag mode must unwind cleanly");
		if (mode == 1U) {
			CHECK(g_flr_writes == 0U && Gu.flrs == 0U && GuIsUnlocked(),
			      "mode=1 must skip FLR and keep unlock");
		} else if (mode == 2U && !flr_resets) {
			CHECK(g_flr_writes == 1U && Gu.flrs == 1U && GuIsUnlocked(),
			      "mode=2 preserved must run 1 FLR and keep unlock");
		} else if (mode == 2U) {
			CHECK(g_flr_writes == 1U && Gu.flrs == 1U && !GuIsUnlocked(),
			      "mode=2 reset-by-FLR must run 1 FLR and report locked");
		} else if (mode == 3U) {
			CHECK(g_flr_writes == 0U && Gu.flrs == 0U && g_tu_plm == 0xffffff8fU &&
			      g_tu_ss0 == 0x88888888U && g_tu_ss1 == 0x8U && g_tu_readout == 0U,
			      "mode=3 must relock PLM while keeping SS0/SS1 unlocked and flrs=0");
			if (tc == 4) CHECK(g_wpr_lo == 0x1ffffe00U, "mode=3 with L0-writable MMU_PLM must reset WPR2_LO");
			else CHECK(g_wpr_lo != 0x1ffffe00U, "mode=3 without L0-writable MMU_PLM must skip WPR2_LO write");
		} else if (mode == 4U) {
			CHECK(g_flr_writes == 0U && Gu.flrs == 0U && g_tu_plm == 0xffffff8fU &&
			      g_tu_ss0 == 0U && g_tu_ss1 == 0U && g_tu_readout == 0x400080U,
			      "mode=4 must revert SS0/SS1 to 0 and relock PLM without FLR");
		} else if (mode == 5U) {
			CHECK(g_flr_writes == 0U && Gu.flrs == 0U && g_sec_imem_writes == 0U &&
			      g_gsp_imem_writes == 128U && g_wpr_hi != 0U &&
			      g_tu_plm == 0xffffff8fU && g_tu_ss0 == 0U && g_tu_ss1 == 2U,
			      "mode=5 must run FWSEC-FRTS only and skip v67, SS0/SS1, and FLR");
		} else if (mode == 6U) {
			CHECK(g_flr_writes == 1U && Gu.flrs == 1U &&
			      gu_tu_snap_ok[0] && gu_tu_snap_ok[1] && gu_tu_snap_ok[2] && gu_tu_snap_ok[3] &&
			      gu_tu_snap_count > 500U && gu_tu_snap_count <= GU_TU_DIFF_MAX_SLOTS,
			      "mode=6 must capture all 4 BAR0 snapshots and finish with 1 FLR");
		} else {
			CHECK(g_flr_writes == 0U && Gu.flrs == 0U && GuIsUnlocked() &&
			      g_sw_scratch6 == 0x12081000U && g_gsp_trans2 == 0x4U && g_gsp_fbif_ctl == 0x190U &&
			      g_sec_trans0 == 0x110U && g_sec_trans1 == 0x110U && g_sec_trans2 == 0x110U &&
			      g_sec_fbif_ctl == 0x110U,
			      "mode=7/8/9 must restore all 7 cold regs, keep unlock, and skip FLR");
			if (mode >= 8U) {
				CHECK(gu_tu_gsp_valid[0] && gu_tu_gsp_valid[4] && gu_tu_frts_valid[0] && gu_tu_frts_valid[4],
				      "mode=8/9 must capture cold GSP and FRTS/WPR2 regs");
			}
		}
	}
#endif

	for (int i = 0; i < GU_ASSET_COUNT; i++) {
		free((void *)GuAssets[i].firmware.data);
		GuAssets[i].firmware.data = NULL;
	}

	printf("test_turing_unlock_path: %u checks, %d failures\n", g_checks, g_failures);
	return g_failures ? 1 : 0;
}

BOOLEAN GuTestDisplayTrue(VOID) { return TRUE; }
BOOLEAN (*mock_disp_fn)(VOID) = GuTestDisplayTrue;
