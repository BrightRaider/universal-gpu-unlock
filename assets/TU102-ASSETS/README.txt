# TU102 / TU104 / TU106 Firmware Assets (Turing Architecture)

This directory is the staging area for NVIDIA Turing (GeForce RTX 20 Series & CMP 40HX/50HX) rate-limiter unlock assets.

Required microcode assets (driver release 610.43.03):
1. booter_load_tu102.bin   <- SEC2 BooterLoadUcode bundle (59,224 bytes, 16-byte production signature)
2. v67-tu102-610.43.03.bin <- TU102 mutex-free V67 signature image (64,000 bytes, opens 0x00409650 & clears WPR2_HI)
3. gsp_tu10x.bin           <- Turing GSP firmware image (29,352,832 bytes)
4. gsp_boot_tu102.bin      <- GSP RM bootloader binary (4,096 bytes)
5. gsp_boot_desc_tu102.bin <- GSP bootloader descriptor v4 (76 bytes)
6. sec2_bl_tu102.bin       <- Turing Falcon bootloader binary for FWSEC-FRTS PIO load (768 bytes)

Supported Turing Hardware:
- TU102: RTX 2080 Ti, TITAN RTX, CMP 50HX, Quadro RTX 6000 / 8000
- TU104: RTX 2080 SUPER, RTX 2080, RTX 2070 SUPER, RTX 2060 (TU104)
- TU106: RTX 2070, RTX 2060 SUPER, RTX 2060 12GB, RTX 2060 6GB, RTX 2060 Mobile/Max-Q, CMP 40HX
