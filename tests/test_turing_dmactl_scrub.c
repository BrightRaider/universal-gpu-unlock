/* SPDX-License-Identifier: GPL-2.0-only */
/*
 * MSVC host test for Turing (TU10x) DMACTL IMEM/DMEM scrub polling after
 * Falcon/SEC2 reset (falcon_reset and hold_sec2_reset in unlock_610.c).
 * Verifies:
 *  1) On Turing (0x1e04), DMACTL (+0x10c, bits 1:2 = mask 0x6) is polled after
 *     HWCFG2 bit 12 until scrub clears, ignoring bit 0 (DMA_RESET = 0x1).
 *  2) Scrub timeouts (>1000 us) and inaccessible/PRI values (0xbadf1234) on
 *     DMACTL are error-tolerated and never abort falcon_reset or hold_sec2_reset.
 *  3) Ada (0x2684) and Ampere (0x2206) leave DMACTL (+0x10c) completely untouched.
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
#define CHECK(cond) do { \
	g_checks++; \
	if (!(cond)) { \
		printf("FAIL line %d: %s\n", __LINE__, #cond); \
		g_failures++; \
	} \
} while (0)

static char g_log_buf[32768];
static size_t g_log_len = 0;

VOID GuLog(const char *Format, ...) {
	char line[1024];
	va_list ap;
	int n;

	va_start(ap, Format);
	n = vsnprintf(line, sizeof(line), Format, ap);
	va_end(ap);
	if (n <= 0)
		return;
	if (g_log_len + (size_t)n < sizeof(g_log_buf)) {
		memcpy(g_log_buf + g_log_len, line, (size_t)n);
		g_log_len += (size_t)n;
		g_log_buf[g_log_len] = '\0';
	}
}

/* Stubs required when linking unlock_610.c standalone */
BOOLEAN GuAd104AssetsValid(VOID) { return TRUE; }
BOOLEAN GuAd104ColdEntry(VOID) { return TRUE; }
BOOLEAN GuAd104PromPlausible(const UINT8 *Prom, UINTN Size) { (void)Prom; (void)Size; return TRUE; }
BOOLEAN GuAd104FwsecMatches(const struct gpu_unlock_fwsec *Fwsec) { (void)Fwsec; return TRUE; }
BOOLEAN GuTestPreflightDisplayOk(VOID) { return TRUE; }

enum dmactl_mode {
	DMACTL_CLEAR_AT_20US = 0,
	DMACTL_TIMEOUT = 1,
	DMACTL_INACCESSIBLE = 2,
};

static enum dmactl_mode g_dmactl_mode = DMACTL_CLEAR_AT_20US;
static UINT32 g_engine_ctl = 0;
static UINT32 g_hwcfg2_val = 0x80000000U;
static UINT32 g_ss0_val = 0x03100062U;
static UINT32 g_ss1_val = 0x2U;
static unsigned int g_dmactl_reads = 0;
static unsigned int g_hwcfg2_reads = 0;
static unsigned int g_bcr_reads = 0;

static EFI_STATUS EFIAPI MockStall(UINTN Microseconds) {
	(void)Microseconds;
	return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockMemRead(EFI_PCI_IO_PROTOCOL *This,
				     EFI_PCI_IO_PROTOCOL_WIDTH Width,
				     UINT8 BarIndex, UINT64 Offset,
				     UINTN Count, VOID *Buffer) {
	UINT32 *out = (UINT32 *)Buffer;
	(void)This;
	if (Width != EfiPciIoWidthUint32 || BarIndex != 0 || Count != 1 || !out)
		return EFI_INVALID_PARAMETER;

	switch ((UINT32)Offset) {
	case 0x00000000U:
		*out = gpu_is_turing_device((u16)Gu.device_id) ? 0x162000a1U : 0x192000a1U;
		return EFI_SUCCESS;
	case GU_FEAT_SS0_OFFSET:
	case GU_TU_FEAT_SS0_OFFSET:
		*out = g_ss0_val;
		return EFI_SUCCESS;
	case GU_FEAT_SS1_OFFSET:
	case GU_TU_FEAT_SS1_OFFSET:
		*out = g_ss1_val;
		return EFI_SUCCESS;
	case SEC2_BASE + 0xf4U:
		g_hwcfg2_reads++;
		*out = g_hwcfg2_val;
		return EFI_SUCCESS;
	case SEC2_BASE + 0x10cU:
		g_dmactl_reads++;
		if (g_dmactl_mode == DMACTL_INACCESSIBLE) {
			*out = 0xbadf1234U;
		} else if (g_dmactl_mode == DMACTL_TIMEOUT) {
			*out = 0x6U;
		} else {
			/* Keep DMA_RESET (bit 0 = 0x1) set even after scrub (bits 1:2 = 0x6) finishes */
			*out = (Gu.ticks < 20ULL) ? 0x7U : 0x1U;
		}
		return EFI_SUCCESS;
	case SEC2_BASE + 0x3c0U:
		*out = g_engine_ctl;
		return EFI_SUCCESS;
	case SEC2_FALCON2 + 0x668U:
		g_bcr_reads++;
		*out = 0x1U;
		return EFI_SUCCESS;
	default:
		*out = 0U;
		return EFI_SUCCESS;
	}
}

static EFI_STATUS EFIAPI MockMemWrite(EFI_PCI_IO_PROTOCOL *This,
				      EFI_PCI_IO_PROTOCOL_WIDTH Width,
				      UINT8 BarIndex, UINT64 Offset,
				      UINTN Count, VOID *Buffer) {
	UINT32 val;
	(void)This;
	if (Width != EfiPciIoWidthUint32 || BarIndex != 0 || Count != 1 || !Buffer)
		return EFI_INVALID_PARAMETER;
	val = *(const UINT32 *)Buffer;
	if ((UINT32)Offset == SEC2_BASE + 0x3c0U)
		g_engine_ctl = val;
	return EFI_SUCCESS;
}

static EFI_BOOT_SERVICES g_mock_bs;
static EFI_PCI_IO_PROTOCOL g_mock_pci;
static struct pci_dev g_mock_pdev;

static void init_reset_env(u16 dev_id, enum dmactl_mode mode,
			   struct unlock_transaction_work *work) {
	memset(&g_mock_bs, 0, sizeof(g_mock_bs));
	memset(&g_mock_pci, 0, sizeof(g_mock_pci));
	memset(&g_mock_pdev, 0, sizeof(g_mock_pdev));
	memset(work, 0, sizeof(*work));
	memset(g_log_buf, 0, sizeof(g_log_buf));
	g_log_len = 0;

	g_dmactl_mode = mode;
	g_engine_ctl = 0;
	g_hwcfg2_val = 0x80000400U; /* bit 31 = pre-reset ok, bit 12 = 0, bit 10 = BCR present */
	g_ss0_val = 0x03100062U;
	g_ss1_val = 0x2U;
	g_dmactl_reads = 0;
	g_hwcfg2_reads = 0;
	g_bcr_reads = 0;

	g_mock_bs.Stall = MockStall;
	g_mock_pci.Mem.Read = MockMemRead;
	g_mock_pci.Mem.Write = MockMemWrite;

	GuInit(&g_mock_bs, &g_mock_pci);
	Gu.bar_base = 0x10000000ULL;
	Gu.bar_size = 0x01000000ULL;
	Gu.device_id = dev_id;
	Gu.is_turing = gpu_is_turing_device(dev_id) ? TRUE : FALSE;
	Gu.is_ampere = gpu_is_ampere_device(dev_id) ? TRUE : FALSE;
	Gu.profile_verified = TRUE;
	Gu.armed = TRUE;
	Gu.owned = TRUE;
	Gu.display_ok = TRUE;
	Gu.prom_checked = TRUE;
	CHECK(GuLatchEntrySelectors(g_ss0_val, g_ss1_val) == TRUE);

	g_mock_pdev.vendor = 0x10de;
	g_mock_pdev.device = dev_id;
	work->pdev = &g_mock_pdev;
	work->bar = (u8 __iomem *)(UINTN)Gu.bar_base;
	work->bar_len = Gu.bar_size;
	work->mapped = true;
	work->selectors_saved = true;
	work->ss0_entry = g_ss0_val;
	work->ss1_entry = g_ss1_val;
}

int main(void) {
	struct unlock_transaction_work work;

	/* 1. Turing (0x1e04): scrub completes after >=20 us even while DMA_RESET bit 0 stays 1 */
	init_reset_env(0x1e04U, DMACTL_CLEAR_AT_20US, &work);
	CHECK(falcon_reset(&work, &gu_sec2) == 0);
	CHECK(!Gu.fault);
	CHECK(g_hwcfg2_reads >= 2);
	CHECK(g_dmactl_reads >= 2);
	CHECK(Gu.ticks >= 20ULL && Gu.ticks < 200ULL);
	CHECK(g_bcr_reads == 0); /* Turing still skips BCR_CTRL wait */

	g_dmactl_reads = 0;
	Gu.ticks = 0;
	CHECK(hold_sec2_reset(&work, "post-FLR") == 0);
	CHECK(!Gu.fault);
	CHECK(g_dmactl_reads >= 2);
	CHECK(Gu.ticks >= 20ULL && Gu.ticks < 200ULL);

	/* 2. Turing (0x1e04): DMACTL timeout (>1000 us) is tolerated cleanly */
	init_reset_env(0x1e04U, DMACTL_TIMEOUT, &work);
	CHECK(falcon_reset(&work, &gu_sec2) == 0);
	CHECK(!Gu.fault);
	CHECK(g_dmactl_reads > 1);
	CHECK(Gu.ticks >= 1000ULL && Gu.ticks <= 1100ULL);
	CHECK(strstr(g_log_buf, "Turing DMACTL scrub timeout (tolerated)") != NULL);
	CHECK(strstr(g_log_buf, "poll timeout:") == NULL);

	g_dmactl_reads = 0;
	Gu.ticks = 0;
	CHECK(hold_sec2_reset(&work, "post-FLR") == 0);
	CHECK(!Gu.fault);
	CHECK(g_dmactl_reads > 1);
	CHECK(Gu.ticks >= 1000ULL && Gu.ticks <= 1100ULL);

	/* 3. Turing (0x1e04): DMACTL PRI inaccessible (0xbadf1234) is tolerated without delay */
	init_reset_env(0x1e04U, DMACTL_INACCESSIBLE, &work);
	CHECK(falcon_reset(&work, &gu_sec2) == 0);
	CHECK(!Gu.fault);
	CHECK(g_dmactl_reads == 1);
	CHECK(Gu.ticks == 0ULL);
	CHECK(strstr(g_log_buf, "Turing DMACTL scrub poll inaccessible (tolerated)") != NULL);

	g_dmactl_reads = 0;
	CHECK(hold_sec2_reset(&work, "post-FLR") == 0);
	CHECK(!Gu.fault);
	CHECK(g_dmactl_reads == 1);

	/* 4. Ada (0x2684) and Ampere (0x2206): DMACTL is never polled during reset */
	init_reset_env(0x2684U, DMACTL_TIMEOUT, &work);
	CHECK(falcon_reset(&work, &gu_sec2) == 0);
	CHECK(hold_sec2_reset(&work, "post-FLR") == 0);
	CHECK(!Gu.fault);
	CHECK(g_dmactl_reads == 0);
	CHECK(Gu.ticks == 0ULL);

	init_reset_env(0x2206U, DMACTL_TIMEOUT, &work);
	CHECK(falcon_reset(&work, &gu_sec2) == 0);
	CHECK(hold_sec2_reset(&work, "post-FLR") == 0);
	CHECK(!Gu.fault);
	CHECK(g_dmactl_reads == 0);
	CHECK(Gu.ticks == 0ULL);

	printf("test_turing_dmactl_scrub: %u checks, %d failures\n", g_checks, g_failures);
	return g_failures ? 1 : 0;
}
