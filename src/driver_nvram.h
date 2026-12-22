/* SPDX-License-Identifier: GPL-2.0-only */
#pragma once
#include <Uefi.h>

/* Architectures (GU_ARCH_BIT_*) whose asset sets [I] stages next to the driver.
 * 0 = only the currently bound GPU's architecture (previous behavior). */
VOID GuSetInstallArchMask(UINT32 mask);
EFI_STATUS GuInstallDriverOption(EFI_HANDLE image, EFI_SYSTEM_TABLE *t);
/* After a successful GuInstallDriverOption: TRUE if the driver went to the internal ESP,
 * FALSE if the entry points to the USB drive. */
BOOLEAN GuDriverInstalledOnEsp(VOID);
/* TRUE if it was registered on the internal partition the boot menu itself runs from
 * (setup without a USB stick). */
BOOLEAN GuDriverInstalledInPlace(VOID);
EFI_STATUS GuRemoveDriverOption(EFI_SYSTEM_TABLE *t);
/* Takes the AdaUnlock entry out of DriverOrder but keeps it, so [I] can restore it. */
EFI_STATUS GuDisableDriverOption(EFI_SYSTEM_TABLE *t);
