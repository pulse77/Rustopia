
/* WARNING: Function: _alloca_probe replaced with injection: alloca_probe */
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x0001402b26ac) */
/* WARNING: Removing unreachable block (ram,0x0001402b21e4) */
/* WARNING: Removing unreachable block (ram,0x0001402b2825) */
/* World tile draw. 2.994 vending branch for 2978 uses 1402bd8e4 to choose cabinet, 1402b8488 to
   draw stock, then bit 9 lock and item/price zero warning overlays. */

void FUN_1402aed48(longlong param_1,ushort param_2,float param_3,float *param_4,float param_5,
                  int *param_6,char param_7,char param_8)

{
  ulonglong uVar1;
  ulonglong uVar2;
  bool bVar3;
  bool bVar4;
  char cVar5;
  byte bVar6;
  short sVar7;
  ushort uVar8;
  undefined2 uVar9;
  ushort uVar10;
  int iVar11;
  undefined4 uVar12;
  uint uVar13;
  uint uVar14;
  int iVar15;
  int iVar16;
  longlong lVar17;
  undefined8 uVar18;
  longlong lVar19;
  longlong lVar20;
  float *pfVar21;
  undefined2 *puVar22;
  undefined4 *puVar23;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar24;
  int *piVar25;
  char *pcVar26;
  byte bVar27;
  uint uVar28;
  undefined8 uVar29;
  undefined1 uVar30;
  float fVar31;
  byte bVar32;
  ulonglong uVar33;
  undefined4 uVar34;
  int *piVar35;
  float fVar36;
  float fVar37;
  float fVar38;
  undefined8 extraout_XMM0_Qb;
  undefined1 auVar39 [16];
  undefined1 auVar40 [16];
  undefined1 auVar41 [16];
  undefined1 auVar42 [16];
  float fVar43;
  float fVar44;
  float fVar45;
  undefined1 auStack_11f8 [32];
  undefined8 local_11d8;
  float *local_11d0;
  uint local_11c8;
  float local_11c0;
  undefined ***local_11b8;
  float *local_11b0;
  byte local_11a8;
  undefined1 local_11a0;
  undefined *local_1198;
  undefined4 local_1190;
  uint local_1188;
  ushort local_1184;
  float local_1180;
  float local_117c;
  char local_1178;
  longlong local_1170;
  uint local_1168;
  float local_1164;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_1160;
  float local_1158;
  float local_1154;
  undefined8 local_1150;
  undefined8 local_1148;
  uint local_1140;
  int *local_1138;
  int local_1130 [2];
  undefined8 local_1128;
  undefined1 local_1120 [4];
  float local_111c;
  float *local_1118;
  float local_1110;
  float local_110c;
  undefined **local_1108;
  float local_1100;
  float local_10fc;
  undefined4 local_10f8;
  undefined8 local_10f4;
  undefined4 local_10ec;
  undefined4 local_10e8;
  undefined1 local_10e4 [4];
  undefined4 local_10e0;
  undefined4 local_10dc;
  float local_10d8;
  int *local_10d0;
  undefined **local_10c8;
  float local_10c0;
  float local_10bc;
  undefined4 local_10b8;
  undefined8 local_10b4;
  undefined4 local_10ac;
  undefined **local_10a8;
  float local_10a0;
  float local_109c;
  undefined4 local_1098;
  undefined8 local_1094;
  undefined4 local_108c;
  undefined1 local_1088 [8];
  undefined **local_1080;
  float local_1078;
  float local_1074;
  short local_1070;
  undefined2 local_106e;
  undefined8 local_106c;
  undefined4 local_1064;
  float local_1060;
  float local_105c;
  float local_1050 [4];
  float local_1040;
  undefined4 local_103c;
  float local_1030 [4];
  float local_1020;
  undefined4 local_101c;
  float local_1010 [4];
  float local_1000 [4];
  float local_ff0;
  undefined4 local_fec;
  float local_fe0 [4];
  float local_fd0;
  undefined4 local_fcc;
  float local_fc0 [4];
  float local_fb0;
  undefined4 local_fac;
  float local_fa0;
  float local_f9c;
  float local_f90;
  float local_f8c;
  float local_f88;
  float local_f84;
  float local_f78 [4];
  float local_f68;
  float local_f64;
  float local_f58;
  float local_f54;
  float local_f48 [4];
  float local_f38;
  undefined4 local_f34;
  float local_f28;
  float local_f24;
  float local_f18;
  float local_f14;
  undefined4 local_f08;
  undefined4 local_f04;
  float local_ef8;
  float local_ef4;
  undefined4 local_ee8;
  undefined4 local_ee4;
  float local_ed8;
  float local_ed4;
  undefined4 local_ec8;
  undefined4 local_ec4;
  float local_eb8;
  float local_eb4;
  undefined4 local_ea8;
  undefined4 local_ea4;
  float local_e98;
  float local_e94;
  undefined4 local_e88;
  undefined4 local_e84;
  float local_e78;
  float local_e74;
  undefined4 local_e68;
  undefined4 local_e64;
  float local_e58;
  float local_e54;
  float local_e48;
  undefined4 local_e44;
  float local_e38;
  undefined4 local_e34;
  float local_e28;
  float local_e24;
  float local_e18;
  float local_e14;
  float local_e08;
  float local_e04;
  float local_df8;
  float local_df4;
  float local_de8;
  float local_de4;
  undefined4 local_dd8;
  undefined4 local_dd4;
  float local_dc8;
  float local_dc4;
  undefined4 local_db8;
  undefined4 local_db4;
  float local_da8;
  float local_da4;
  undefined4 local_d98;
  undefined4 local_d94;
  float local_d88;
  float local_d84;
  float local_d78;
  undefined4 local_d74;
  float local_d68;
  float local_d64;
  float local_d58;
  undefined4 local_d54;
  float local_d48;
  float local_d44;
  float local_d38;
  undefined4 local_d34;
  float local_d28;
  float local_d24;
  undefined4 local_d18;
  undefined4 local_d14;
  float local_d08;
  float local_d04;
  undefined4 local_cf8;
  undefined4 local_cf4;
  float local_ce8;
  float local_ce4;
  undefined4 local_cd8;
  undefined4 local_cd4;
  float local_cc8;
  float local_cc4;
  undefined4 local_cb8;
  undefined4 local_cb4;
  undefined4 local_ca8;
  undefined4 local_ca4;
  undefined4 local_c98;
  undefined4 local_c94;
  float local_c88;
  float local_c84;
  float local_c78;
  undefined4 local_c74;
  float local_c68;
  float local_c64;
  undefined4 local_c58;
  undefined4 local_c54;
  float local_c48;
  float local_c44;
  float local_c38;
  undefined4 local_c34;
  float local_c28;
  float local_c24;
  float local_c18;
  undefined4 local_c14;
  undefined4 local_c08;
  undefined4 local_c04;
  float local_bf8;
  float local_bf4;
  undefined4 local_be8;
  undefined4 local_be4;
  float local_bd8;
  float local_bd4;
  undefined4 local_bc8;
  undefined4 local_bc4;
  float local_bb8;
  float local_bb4;
  undefined4 local_ba8;
  undefined4 local_ba4;
  float local_b98;
  float local_b94;
  undefined4 local_b88;
  undefined4 local_b84;
  float local_b78;
  float local_b74;
  undefined4 local_b68;
  undefined4 local_b64;
  float local_b58;
  float local_b54;
  float local_b48;
  undefined4 local_b44;
  float local_b38;
  float local_b34;
  float local_b28;
  undefined4 local_b24;
  float local_b18;
  float local_b14;
  undefined4 local_b08;
  undefined4 local_b04;
  float local_af8;
  float local_af4;
  undefined4 local_ae8;
  undefined4 local_ae4;
  float local_ad8;
  float local_ad4;
  undefined4 local_ac8;
  undefined4 local_ac4;
  float local_ab8;
  float local_ab4;
  undefined4 local_aa8;
  undefined4 local_aa4;
  float local_a98;
  float local_a94;
  undefined4 local_a88;
  undefined4 local_a84;
  float local_a78;
  float local_a74;
  float local_a68;
  undefined4 local_a64;
  float local_a58;
  float local_a54;
  float local_a48;
  undefined4 local_a44;
  undefined4 local_a38;
  undefined4 local_a34;
  undefined4 local_a28;
  undefined4 local_a24;
  undefined4 local_a18;
  undefined4 local_a14;
  undefined4 local_a08;
  undefined4 local_a04;
  undefined4 local_9f8;
  undefined4 local_9f4;
  float local_9e8 [4];
  float local_9d8;
  undefined4 local_9d4;
  float local_9c8 [4];
  float local_9b8;
  float local_9b4;
  float local_9a8 [4];
  float local_998;
  float local_994;
  float local_988;
  float local_984;
  float local_978;
  float local_974;
  float local_968;
  float local_964;
  float local_958;
  float local_954;
  float local_948;
  float local_944;
  float local_938;
  float local_934;
  float local_928;
  float local_924;
  float local_918;
  float local_914;
  float local_908;
  float local_904;
  float local_8f8;
  undefined4 local_8f4;
  float local_8e8;
  float local_8e4;
  float local_8d8;
  float local_8d4;
  float local_8c8;
  float local_8c4;
  undefined4 local_8b8;
  undefined4 local_8b4;
  float local_8a8 [4];
  float local_898;
  undefined4 local_894;
  float local_888 [4];
  float local_878;
  undefined4 local_874;
  float local_868 [4];
  float local_858;
  undefined4 local_854;
  float local_848 [4];
  float local_838;
  undefined4 local_834;
  float local_828 [4];
  float local_818;
  undefined4 local_814;
  float local_808 [4];
  float local_7f8;
  undefined4 local_7f4;
  float local_7e8 [4];
  float local_7d8;
  undefined4 local_7d4;
  float local_7c8 [4];
  float local_7b8;
  undefined4 local_7b4;
  float local_7a8 [4];
  float local_798;
  undefined4 local_794;
  float local_788;
  float local_784;
  float local_778;
  undefined4 local_774;
  float local_768 [4];
  float local_758;
  undefined4 local_754;
  float local_748 [4];
  float local_738;
  undefined4 local_734;
  float local_728 [4];
  float local_718;
  undefined4 local_714;
  float local_708 [4];
  float local_6f8;
  undefined4 local_6f4;
  float local_6e8 [4];
  float local_6d8;
  undefined4 local_6d4;
  undefined4 local_6c8;
  undefined4 local_6c4;
  undefined4 local_6b8;
  undefined4 local_6b4;
  float local_6a8 [4];
  float local_698;
  undefined4 local_694;
  float local_688;
  float local_684;
  float local_678;
  float local_674;
  float local_668;
  float local_664;
  float local_658;
  undefined4 local_654;
  float local_648;
  float local_644;
  float local_638;
  undefined4 local_634;
  float local_628 [4];
  float local_618;
  undefined4 local_614;
  float local_608;
  float local_604;
  float local_5f8;
  float local_5f4;
  float local_5e8;
  float local_5e4;
  float local_5d8;
  float local_5d4;
  float local_5c8;
  float local_5c4;
  float local_5b8;
  float local_5b4;
  float local_5a8;
  float local_5a4;
  float local_598;
  float local_594;
  float local_588;
  float local_584;
  float local_578;
  float local_574;
  float local_568;
  float local_564;
  float local_558;
  float local_554;
  float local_548 [4];
  float local_538;
  undefined4 local_534;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_528 [16];
  undefined8 local_518;
  undefined8 local_510;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_508 [16];
  undefined8 local_4f8;
  undefined8 local_4f0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_4e8 [16];
  undefined8 local_4d8;
  undefined8 local_4d0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_4c8 [16];
  undefined8 local_4b8;
  undefined8 local_4b0;
  undefined1 local_4a8 [8];
  undefined8 local_4a0;
  undefined1 local_498 [8];
  undefined1 local_490 [8];
  undefined1 local_488 [8];
  undefined1 local_480 [8];
  undefined1 local_478 [8];
  undefined1 local_470 [8];
  undefined1 local_468 [8];
  undefined1 local_460 [8];
  undefined1 local_458 [8];
  undefined1 local_450 [16];
  undefined1 local_440 [8];
  undefined1 local_438 [8];
  undefined1 local_430 [8];
  undefined1 local_428 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_408 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_3e8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_3c8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_3a8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_388 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_368 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_348 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_328;
  undefined7 uStack_327;
  undefined8 local_318;
  ulonglong local_310;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_308 [16];
  undefined8 local_2f8;
  undefined8 local_2f0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_2e8 [16];
  longlong local_2d8;
  undefined8 local_2d0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_2c8 [16];
  longlong local_2b8;
  undefined8 local_2b0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_2a8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_288 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_268 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_248 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_228 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_208 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_1e8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_1c8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_1a8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_188 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_168 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_148 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_128 [32];
  undefined8 local_108;
  float local_100;
  float local_fc;
  ulonglong local_f8;
  undefined8 local_48;
  
  local_48 = 0x1402aed67;
  local_4a0 = 0xfffffffffffffffe;
  local_f8 = DAT_1403fff60 ^ (ulonglong)auStack_11f8;
  local_10d0 = param_6;
  local_1168 = 0;
  DAT_14050be8c = DAT_14050be8c + 1;
  local_1184 = param_2;
  local_1180 = param_3;
  local_1170 = param_1;
  local_1118 = param_4;
  lVar17 = FUN_1400a20d8();
  piVar35 = (int *)((ulonglong)local_1184 * 0x378 + *(longlong *)(lVar17 + 8));
  if (piVar35 == (int *)0x0) {
    DAT_14050be90 = DAT_14050be90 + 3.0;
    return;
  }
  local_1138 = piVar35;
  if (param_6 != (int *)0x0) {
    if ((param_5 == 0.0) && (param_7 != '\0')) {
      cVar5 = FUN_14027c9d8();
      if (cVar5 == '\0') {
        param_6[0x11] = 0;
        iVar11 = FUN_1402d3d58();
        if (iVar11 % 100 == 10) {
          DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
        }
      }
      else {
        FUN_1402bd5ec(param_1,param_6);
      }
    }
    if ((((float)param_6[0x11] == (float)param_6[0x10]) && (0.99999 <= (float)param_6[0x11])) &&
       (cVar5 = FUN_14027c9d8(), cVar5 != '\0')) {
      DAT_14050be8c = DAT_14050be8c + 0x14;
      *(undefined1 *)(param_6 + 0x12) = 1;
      FUN_1402bd8e4(param_1,param_6,param_7);
      fVar36 = 102.307;
      goto LAB_1402b8085;
    }
    *(undefined1 *)(param_6 + 0x12) = 0;
  }
  if ((param_7 == '\0') && (local_1184 == 0x1286)) {
    if (param_6 != (int *)0x0) {
      if ((*(byte *)(param_6 + 2) >> 6 & 1) != 0) {
        return;
      }
      goto LAB_1402aef59;
    }
  }
  else {
LAB_1402aef59:
    if (local_1184 == 0xcf4) {
      if (param_6 != (int *)0x0) {
        uVar18 = FUN_14028f920(param_6,local_498);
        FUN_1402bc3dc(param_1,uVar18,param_5,param_6);
        return;
      }
    }
    else if ((local_1184 == 0x180c) && ((~(*(byte *)(param_6 + 2) >> 6) & 1) != 0)) {
      return;
    }
  }
  uVar18 = FUN_1400a6ea0();
  lVar17 = FUN_1402a5bcc(uVar18);
  local_1140 = 0xffffffff;
  uVar33 = 0xffffffff;
  local_1150 = 0xffffffff;
  local_1128 = lVar17;
  if (param_5 == 0.0) {
    if (param_7 == '\0') {
      if (((param_6 == (int *)0x0) || (cVar5 = FUN_14028f124(), cVar5 == '\0')) ||
         (*(longlong *)(param_6 + 10) == 0)) goto LAB_1402af0f6;
      FUN_140253bf0(*(longlong *)(param_6 + 10),local_428);
      uVar13 = FUN_1402accd8();
      uVar33 = (ulonglong)uVar13;
      local_1150 = uVar33;
    }
    else if (local_1184 == 0x646) {
      DAT_14050be90 = DAT_14050be90 + 8011.36;
      uVar33 = (ulonglong)(*(int *)(param_1 + 0x1964) * 0x1010100 + 0xff);
      DAT_14050be8c = DAT_14050be8c + 1;
      local_1150 = uVar33;
    }
    else {
LAB_1402af0f6:
      if (piVar35[0x16] == 0x24) {
        DAT_14050be90 = DAT_14050be90 + 79181.7;
        lVar19 = FUN_1400a20d8();
        uVar33 = (ulonglong)
                 *(uint *)(((ulonglong)local_1184 + 1) * 0x378 + *(longlong *)(lVar19 + 8) + 200);
        local_1150 = uVar33;
        goto LAB_1402af149;
      }
    }
LAB_1402af16b:
    if ((param_6 != (int *)0x0) && ((*(ushort *)(param_6 + 2) & 0xe000) != 0)) {
      DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
      bVar6 = (byte)((ushort)(short)param_6[2] >> 8);
      bVar27 = (-((bVar6 >> 5 & 1) != 0) & 0xc3U) + 0x3c;
      bVar32 = (-((bVar6 >> 6 & 1) != 0) & 0xc3U) + 0x3c;
      bVar6 = (-((short)param_6[2] < 0) & 0xc3U) + 0x3c;
      uVar13 = (uint)bVar32;
      uVar14 = (uint)bVar6;
      if ((bVar27 == 0xff) && ((bVar27 = 0xff, bVar32 == 0xff && (uVar13 = 0xff, bVar6 == 0xff)))) {
        uVar14 = 0x3c;
        uVar13 = 0x3c;
        bVar27 = 0x3c;
      }
      uVar33 = (ulonglong)(((uVar14 * 0x100 + uVar13) * 0x100 + (uint)bVar27) * 0x100 + 0xff);
      local_1150 = uVar33;
    }
  }
  else {
    uVar33 = (ulonglong)(uint)param_5;
    if ((SUB41(param_5,0) != -1) && ((*(byte *)((longlong)piVar35 + 0x72) >> 6 & 1) != 0)) {
      return;
    }
    local_1150 = uVar33;
    if (((param_7 == '\0') && (cVar5 = FUN_14028f124(), cVar5 != '\0')) &&
       ((*(longlong *)(param_6 + 10) != 0 && (((byte)((ushort)(short)param_6[2] >> 9) & 1) != 0))))
    {
      DAT_14050be90 = DAT_14050be90 + 9.0;
      uVar33 = 0xffffff80;
      local_1150 = uVar33;
    }
LAB_1402af149:
    if (param_5 == 0.0) goto LAB_1402af16b;
  }
  local_1188 = local_1188 & 0xffffff00;
  if (param_6 != (int *)0x0) {
    if (((piVar35[0x16] == 0x12) && (iVar11 = FUN_14008c41c(10), iVar11 == 0)) &&
       (*(int **)(param_1 + 0x158) = param_6, DAT_14050be90 < 185.37)) {
      DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
    }
    FUN_1402c0728(param_1,param_6,piVar35);
    param_3 = (float)FUN_1402bd8e4(param_1,param_6,param_7);
    local_1180 = param_3;
    if ((piVar35[0xb9] & 0x1000U) != 0) {
      FUN_1401b4b80();
      FUN_1401b4b80();
      *(undefined4 *)(lVar17 + 0x3c) = 1;
      FUN_140080d10(lVar17,1);
      DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
      fVar36 = (float)FUN_1400904a4(1000);
      fVar44 = fVar36 * 0.5 + 0.5;
      lVar19 = FUN_1401b4b80();
      fVar36 = *(float *)(lVar19 + 0x20);
      fVar31 = *(float *)(lVar19 + 0x24);
      iVar11 = 0;
      do {
        FUN_1402cfcd0();
        FUN_1402d0260();
        FUN_1401b4b80();
        FUN_1401b4b80();
        local_f78[0] = 0.0;
        local_f78[1] = 0.0;
        uVar1 = (longlong)(int)param_3 / (longlong)*(int *)(lVar17 + 0x80);
        uVar2 = (longlong)(int)param_3 % (longlong)*(int *)(lVar17 + 0x80);
        local_1190 = 0;
        local_1198 = (undefined *)0x0;
        local_11a0 = 0;
        local_11a8 = 0;
        local_11b0 = local_f78;
        local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
        local_11c0 = -1.180104e-38;
        local_11c8 = 0;
        local_11d0 = &local_f68;
        local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)uVar1);
        local_f68 = fVar36 + fVar44;
        local_f64 = fVar31 + fVar44;
        FUN_1400826b4(lVar17,uVar2 & 0xffffffff,uVar1 & 0xffffffff,uVar2 & 0xffffffff);
        iVar11 = iVar11 + 1;
      } while (iVar11 < 4);
      *(undefined4 *)(lVar17 + 0x3c) = 2;
      FUN_140080d10(lVar17);
      DAT_14050be8c = DAT_14050be8c + 3;
      param_6 = local_10d0;
      piVar35 = local_1138;
    }
    if (((((*(byte *)((longlong)piVar35 + 0x72) & 1) != 0) || (*piVar35 == 0xe02)) ||
        (*piVar35 == 0x125c)) &&
       (local_1188 = local_1188 & 0xff, (*(byte *)(param_6 + 2) >> 5 & 1) != 0)) {
      local_1188 = 1;
    }
    if (((param_7 == '\0') && (piVar35[0x16] == 0x1a)) && (param_8 == '\0')) {
      DAT_14050be8c = DAT_14050be8c + 0x32;
      param_3 = (float)((int)param_3 + *(int *)(lVar17 + 0x80));
      local_1180 = param_3;
    }
    if (local_1184 == 0xb82) {
      lVar19 = FUN_1400a6e18();
      if (((0.5 < *(float *)(lVar19 + 0x1320) || *(float *)(lVar19 + 0x1320) == 0.5) ||
          (param_7 != '\0')) || (param_8 != '\0')) {
LAB_1402af5c2:
        if (param_5 != 0.0) {
          if ((param_7 == '\0') && (param_8 == '\0')) goto LAB_1402af5d6;
LAB_1402af5e1:
          if (param_5 != 0.0) goto LAB_1402af637;
        }
        if (param_7 == '\0') {
          if (param_8 != '\0') {
            if ((*(longlong *)(param_6 + 10) != 0) &&
               (*(int *)(*(longlong *)(param_6 + 10) + 0xc) != 0)) {
              uVar18 = FUN_1400a20d8();
              uVar18 = FUN_140278860(uVar18);
              uVar12 = FUN_140236674(uVar18);
              uVar13 = FUN_1402366e4(uVar12);
              uVar33 = (ulonglong)uVar13;
              local_1150 = uVar33;
              goto LAB_1402af637;
            }
            goto LAB_1402af63f;
          }
          goto LAB_1402af64b;
        }
      }
      else {
        if (param_5 != 0.0) {
LAB_1402af5d6:
          param_3 = (float)((int)param_3 - *(int *)(lVar17 + 0x80));
          local_1180 = param_3;
          goto LAB_1402af5e1;
        }
        if ((*(longlong *)(param_6 + 10) != 0) && (*(int *)(*(longlong *)(param_6 + 10) + 0xc) != 0)
           ) {
          DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
          FUN_1401b4b80();
          local_f58 = *param_4;
          local_f54 = param_4[1];
          uVar12 = *(undefined4 *)(*(longlong *)(param_6 + 10) + 0xc);
          uVar18 = FUN_1400a20d8();
          uVar18 = FUN_140278860(uVar18,uVar12);
          local_11c0 = 0.0;
          local_11c8 = 2;
          local_11d0 = (float *)CONCAT44(local_11d0._4_4_,1);
          local_11d8 = (float *)CONCAT44(local_11d8._4_4_,0xffffffff);
          FUN_140234710(uVar18);
          goto LAB_1402af5c2;
        }
      }
    }
    else {
LAB_1402af637:
      if (param_7 == '\0') {
LAB_1402af63f:
        if (param_8 == '\0') {
LAB_1402af64b:
          if ((param_5 == 0.0) && (local_1184 == 0x1150)) {
            if ((*(longlong *)(param_6 + 10) == 0) ||
               (*(int *)(*(longlong *)(param_6 + 10) + 0x7c) == 0)) goto LAB_1402af961;
            local_f48[0] = 0.0;
            local_f48[1] = 0.0;
            lVar19 = FUN_1401b4b80();
            local_f38 = *(float *)(lVar19 + 0x20);
            local_f34 = *(undefined4 *)(lVar19 + 0x24);
            local_1190 = 0;
            local_1198 = &DAT_140409480;
            local_11a0 = 0;
            local_11a8 = (byte)local_1188;
            local_11b0 = local_f48;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11c0 = (float)uVar33;
            local_11c8 = 0;
            local_11d0 = &local_f38;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,9);
            FUN_1400826b4(lVar17);
          }
        }
      }
      if (local_1184 == 0xddc) {
        if (((param_5 != 0.0) || (*(longlong *)(param_6 + 10) == 0)) ||
           (*(int *)(*(longlong *)(param_6 + 10) + 0x7c) == 0)) goto LAB_1402af961;
        FUN_1401b4b80();
        local_f28 = *param_4;
        local_f24 = param_4[1];
        uVar12 = *(undefined4 *)(*(longlong *)(param_6 + 10) + 0x7c);
        uVar18 = FUN_1400a20d8();
        uVar18 = FUN_140278860(uVar18,uVar12);
        local_11c0 = 0.0;
        local_11c8 = 2;
        local_11d0 = (float *)CONCAT44(local_11d0._4_4_,1);
        local_11d8 = (float *)CONCAT44(local_11d8._4_4_,0xffffffff);
        FUN_140234710(uVar18,&local_f28);
      }
      if (local_1184 == 0x161c) {
        DAT_14050be90 = DAT_14050be90 + 213420.0;
        uVar18 = FUN_1401b4b64();
        lVar19 = FUN_1402568c0(uVar18,param_6,0);
        if (lVar19 == 0) {
          FUN_140292ab0(param_6,0);
          DAT_14050be8c = DAT_14050be8c + 0x32;
        }
        else {
          iVar11 = FUN_1402d3d58();
          if (iVar11 % 100 == 0x13) {
            DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
          }
          uVar18 = FUN_1401b4b64();
          local_1160 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                       FUN_1402568c0(uVar18,param_6,lVar19);
          if (local_1160 == (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0)
          {
            FUN_140292ab0(param_6,0);
          }
          else {
            DAT_14050be8c = DAT_14050be8c + 0x34;
            iVar11 = FUN_140253ba8();
            if (iVar11 == 0) {
              FUN_140292ab0(param_6,0xfa);
              if (((*(uint *)(lVar19 + 0x15f0) >> 5 & 1) == 0) ||
                 ((*(uint *)(local_1160 + 0x15f0) >> 5 & 1) == 0)) {
                DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
                uVar18 = FUN_14028f920(param_6,local_488);
                uVar29 = 0x39;
              }
              else {
                uVar18 = FUN_14028f920(param_6,local_490);
                uVar29 = 0x3a;
              }
              local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
              FUN_14019c228(local_1170 + 200,uVar29,uVar18);
            }
          }
        }
      }
    }
LAB_1402af961:
    if (((uint)piVar35[0x1d] >> 10 & 1) != 0) {
      DAT_14050be8c = DAT_14050be8c + 1;
      pbVar24 = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)(param_6 + 10);
      local_1160 = pbVar24;
      if (pbVar24 != (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0) {
        DAT_14050be90 = DAT_14050be90 + 9.0;
        lVar19 = FUN_1401b4b80();
        fVar44 = *(float *)(lVar19 + 0x20) * 16.0 + *param_4;
        lVar19 = FUN_1401b4b80();
        fVar45 = *(float *)(lVar19 + 0x24) * 16.0 + param_4[1];
        fVar31 = (float)(*(int *)(pbVar24 + 0xf4) >> 0x10);
        DAT_14050be8c = DAT_14050be8c + 0x3f;
        local_1164 = (float)(int)(short)*(int *)(pbVar24 + 0xf4);
        local_117c = fVar31;
        uVar18 = FUN_1400a20d8();
        fVar36 = local_1164;
        if (fVar31 == 0.0) {
          FUN_1402788a8(uVar18,local_1164);
          local_117c = fVar36;
        }
        else {
          FUN_1402788a8(uVar18,fVar31);
          fVar36 = fVar31;
        }
        uVar18 = FUN_1400a20d8();
        FUN_1402788a8(uVar18,local_1164);
        if (DAT_14050be90 < 69.1897) {
          DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
        }
        uVar13 = (uint)uVar33;
        local_1158 = param_5;
        local_100 = param_5;
        if ((fVar36 == 0.0) && (local_1164 == 0.0)) {
          iVar11 = *piVar35;
          uVar18 = FUN_1400a20d8();
          FUN_1402788a8(uVar18,iVar11 + 1);
          iVar11 = *piVar35;
          uVar18 = FUN_1400a20d8();
          lVar19 = FUN_1402788a8(uVar18,iVar11 + 1);
LAB_1402afb6c:
          local_1164 = param_5;
          if (0xe0 < (uVar13 & 0xff)) {
            local_1164 = *(float *)(lVar19 + 0xc4);
            local_1158 = *(float *)(lVar19 + 0xc4);
          }
          local_108 = CONCAT44(local_1158,local_1164);
          if (DAT_14050be90 < 15.442) {
            DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
          }
          local_117c = param_5;
          if (0xe0 < (uVar13 & 0xff)) {
            local_100 = *(float *)(lVar19 + 200);
            local_117c = *(float *)(lVar19 + 200);
          }
        }
        else {
          uVar18 = FUN_1400a20d8();
          local_1148 = FUN_140278860(uVar18,(int)fVar36 + 1);
          fVar36 = local_1164;
          uVar18 = FUN_1400a20d8();
          lVar19 = FUN_140278860(uVar18,(int)fVar36 + 1);
          DAT_14050be90 = DAT_14050be90 + 7.0;
          if (local_117c == 0.0) goto LAB_1402afb6c;
          uVar14 = uVar13 & 0xff;
          local_1164 = param_5;
          if (0xe0 < uVar14) {
            local_1164 = *(float *)(lVar19 + 0xc4);
          }
          DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be90 + (int)DAT_14050be88);
          if (0xe0 < uVar14) {
            local_1158 = *(float *)(local_1148 + 0xc4);
          }
          local_108 = CONCAT44(local_1158,local_1164);
          if (0xe0 < uVar14) {
            local_100 = *(float *)(lVar19 + 200);
          }
          if (DAT_14050be90 < 19.7297) {
            DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
          }
          local_117c = param_5;
          if (0xe0 < uVar14) {
            local_117c = *(float *)(local_1148 + 200);
          }
        }
        local_1154 = local_100;
        local_fc = local_117c;
        if (((ushort)(local_1184 + 0xe936) < 99) && ((local_1184 & 1) == 0)) {
          iVar11 = FUN_1402d3d58();
          if (iVar11 == (iVar11 / 100) * 100) {
            DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
          }
          if (*(int *)(local_1160 + 0xf8) < 6) {
            local_1138 = (int *)CONCAT44(local_1138._4_4_,8);
          }
          else {
            local_1138 = (int *)0x4;
            if (*(int *)(local_1160 + 0xf8) < 0xb) {
              local_1138 = (int *)0xc;
            }
          }
          lVar19 = FUN_14029f354(*(longlong *)(local_1170 + 8) + 0x10,
                                 *(undefined1 *)((longlong)param_6 + 10),
                                 *(byte *)((longlong)param_6 + 0xb) + 1);
          if ((lVar19 != 0) &&
             (((sVar7 = FUN_140292ca0(lVar19), sVar7 == 0x16c6 ||
               (sVar7 = FUN_140292ca0(lVar19), sVar7 == 0x16c8)) ||
              ((uVar8 = FUN_140292ca0(lVar19), 0x16c9 < uVar8 &&
               (uVar8 = FUN_140292ca0(lVar19), uVar8 < 0x172d)))))) {
            local_1138 = (int *)CONCAT44(local_1138._4_4_,(int)local_1138 + 1);
          }
          local_f18 = fVar44;
          local_f14 = fVar45;
          lVar19 = FUN_1401b4b80();
          local_f08 = *(undefined4 *)(lVar19 + 0x20);
          local_f04 = *(undefined4 *)(lVar19 + 0x24);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          local_11a8 = 0;
          local_11b0 = &local_f18;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c8 = 1;
          local_11d0 = (float *)&local_f08;
          local_11d8._0_4_ = 0xc;
          local_11c0 = (float)uVar13;
          FUN_1400826b4(lVar17);
          local_ef8 = fVar44;
          local_ef4 = fVar45;
          lVar19 = FUN_1401b4b80();
          local_ee8 = *(undefined4 *)(lVar19 + 0x20);
          local_ee4 = *(undefined4 *)(lVar19 + 0x24);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          local_11a8 = 0;
          local_11b0 = &local_ef8;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c8 = 1;
          local_11d0 = (float *)&local_ee8;
          local_11d8._0_4_ = 0xf;
          local_11c0 = (float)uVar13;
          FUN_1400826b4(lVar17);
          local_ed8 = fVar44;
          local_ed4 = fVar45;
          lVar19 = FUN_1401b4b80();
          local_ec8 = *(undefined4 *)(lVar19 + 0x20);
          local_ec4 = *(undefined4 *)(lVar19 + 0x24);
          uVar33 = (longlong)(int)param_3 / (longlong)*(int *)(lVar17 + 0x80);
          uVar1 = (longlong)(int)param_3 % (longlong)*(int *)(lVar17 + 0x80);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          local_11a8 = 0;
          local_11b0 = &local_ed8;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c0 = local_1164;
          local_11c8 = 1;
          local_11d0 = (float *)&local_ec8;
          local_11d8._0_4_ = (uint)uVar33;
          FUN_1400826b4(lVar17,uVar1 & 0xffffffff,uVar33 & 0xffffffff,uVar1 & 0xffffffff);
          DAT_14050be8c = DAT_14050be8c + 1;
          local_eb8 = fVar44;
          local_eb4 = fVar45;
          lVar19 = FUN_1401b4b80();
          local_ea8 = *(undefined4 *)(lVar19 + 0x20);
          local_ea4 = *(undefined4 *)(lVar19 + 0x24);
          uVar33 = (longlong)(int)((int)param_3 + 1U) / (longlong)*(int *)(lVar17 + 0x80);
          uVar1 = (longlong)(int)((int)param_3 + 1U) % (longlong)*(int *)(lVar17 + 0x80);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          local_11a8 = 0;
          local_11b0 = &local_eb8;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c0 = local_1158;
          local_11c8 = 1;
          local_11d0 = (float *)&local_ea8;
          local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)uVar33);
          FUN_1400826b4(lVar17,uVar1 & 0xffffffff,uVar33 & 0xffffffff,uVar1 & 0xffffffff);
          local_310 = 0xf;
          local_318 = 0;
          local_328 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
          FUN_140004d38(&local_328,piVar35 + 4,0,0xffffffffffffffff);
          local_2f0 = 0xf;
          local_2f8 = 0;
          local_308[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
          DAT_14050be90 = DAT_14050be90 + 21424.9;
          pbVar24 = &local_328;
          if (0xf < local_310) {
            pbVar24 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                      CONCAT71(uStack_327,local_328);
          }
          local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
          cVar5 = FUN_140285424(pbVar24,"(Filigree)",local_308,1);
          if (cVar5 == '\0') {
            pbVar24 = &local_328;
            if (0xf < local_310) {
              pbVar24 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        CONCAT71(uStack_327,local_328);
            }
            local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
            cVar5 = FUN_140285424(pbVar24,"(Harlequin)",local_308,1);
            if (cVar5 == '\0') {
              pbVar24 = &local_328;
              if (0xf < local_310) {
                pbVar24 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                          CONCAT71(uStack_327,local_328);
              }
              local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
              cVar5 = FUN_140285424(pbVar24,"(Plaid)",local_308,1);
              if (cVar5 == '\0') {
                pbVar24 = &local_328;
                if (0xf < local_310) {
                  pbVar24 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                            CONCAT71(uStack_327,local_328);
                }
                local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
                cVar5 = FUN_140285424(pbVar24,"(Cross)",local_308,1);
                if (cVar5 == '\0') {
                  pbVar24 = &local_328;
                  if (0xf < local_310) {
                    pbVar24 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                              CONCAT71(uStack_327,local_328);
                  }
                  local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
                  cVar5 = FUN_140285424(pbVar24,"(Slant)",local_308,1);
                  if (cVar5 == '\0') {
                    pbVar24 = &local_328;
                    if (0xf < local_310) {
                      pbVar24 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                CONCAT71(uStack_327,local_328);
                    }
                    local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
                    cVar5 = FUN_140285424(pbVar24,"(Panel)",local_308,1);
                    if (cVar5 == '\0') {
                      pbVar24 = &local_328;
                      if (0xf < local_310) {
                        pbVar24 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *
                                  )CONCAT71(uStack_327,local_328);
                      }
                      local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
                      cVar5 = FUN_140285424(pbVar24,"(Stripe)",local_308,1);
                      if (cVar5 == '\0') {
                        pbVar24 = &local_328;
                        if (0xf < local_310) {
                          pbVar24 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                     *)CONCAT71(uStack_327,local_328);
                        }
                        local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
                        cVar5 = FUN_140285424(pbVar24,"(Flame)",local_308,1);
                        if (cVar5 == '\0') {
                          pbVar24 = &local_328;
                          if (0xf < local_310) {
                            pbVar24 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                       *)CONCAT71(uStack_327,local_328);
                          }
                          local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
                          cVar5 = FUN_140285424(pbVar24,"(Division)",local_308,1);
                          if (cVar5 == '\0') {
                            iVar11 = (int)param_3 + 2;
                          }
                          else {
                            DAT_14050be8c = DAT_14050be8c + 1;
                            iVar11 = (int)param_3 + 0x14;
                          }
                        }
                        else {
                          iVar11 = (int)param_3 + 0x12;
                          if (DAT_14050be90 < 154.925) {
                            DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
                          }
                        }
                      }
                      else {
                        DAT_14050be90 = DAT_14050be90 + 3.0;
                        iVar11 = (int)param_3 + 0x10;
                      }
                    }
                    else {
                      iVar11 = (int)param_3 + 0xe;
                    }
                  }
                  else {
                    iVar11 = (int)param_3 + 0xc;
                  }
                }
                else {
                  iVar11 = (int)param_3 + 10;
                }
              }
              else {
                iVar11 = FUN_1402d3d58();
                if (iVar11 % 100 == 8) {
                  DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
                }
                iVar11 = (int)param_3 + 8;
              }
            }
            else {
              iVar11 = (int)param_3 + 6;
            }
          }
          else {
            iVar11 = (int)param_3 + 4;
            DAT_14050be8c = DAT_14050be8c + 2;
          }
          local_e98 = fVar44;
          local_e94 = fVar45;
          lVar19 = FUN_1401b4b80();
          local_e88 = *(undefined4 *)(lVar19 + 0x20);
          local_e84 = *(undefined4 *)(lVar19 + 0x24);
          uVar33 = (longlong)iVar11 / (longlong)*(int *)(lVar17 + 0x80);
          uVar1 = (longlong)iVar11 % (longlong)*(int *)(lVar17 + 0x80);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          local_11a8 = 0;
          local_11b0 = &local_e98;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c0 = local_1154;
          local_11c8 = 1;
          local_11d0 = (float *)&local_e88;
          local_11d8._0_4_ = (int)uVar33;
          FUN_1400826b4(lVar17,uVar1 & 0xffffffff,uVar33 & 0xffffffff,uVar1 & 0xffffffff);
          local_e78 = fVar44;
          local_e74 = fVar45;
          lVar19 = FUN_1401b4b80();
          local_e68 = *(undefined4 *)(lVar19 + 0x20);
          local_e64 = *(undefined4 *)(lVar19 + 0x24);
          uVar33 = (longlong)(iVar11 + 1) / (longlong)*(int *)(lVar17 + 0x80);
          uVar1 = (longlong)(iVar11 + 1) % (longlong)*(int *)(lVar17 + 0x80);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          local_11a8 = 0;
          local_11b0 = &local_e78;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c0 = local_117c;
          local_11c8 = 1;
          local_11d0 = (float *)&local_e68;
          local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)uVar33);
          FUN_1400826b4(lVar17,uVar1 & 0xffffffff,uVar33 & 0xffffffff,uVar1 & 0xffffffff);
          DAT_14050be8c = DAT_14050be8c + 0x24;
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_308);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_328);
          return;
        }
        if ((ushort)(local_1184 + 0xe942) < 7) {
          if (DAT_14050be90 < 46.0023) {
            DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
          }
          iVar11 = (int)param_3 + ((int)param_3 % *(int *)(lVar17 + 0x80)) * 3;
          DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
          lVar19 = 0;
          do {
            local_e58 = fVar44;
            local_e54 = fVar45;
            lVar20 = FUN_1401b4b80();
            local_e48 = *(float *)(lVar20 + 0x20);
            local_e44 = *(undefined4 *)(lVar20 + 0x24);
            local_1190 = 0;
            local_1198 = &DAT_140409480;
            local_11a0 = 0;
            local_11a8 = 0;
            local_11b0 = &local_e58;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11c0 = *(float *)((longlong)&local_108 + lVar19 * 4);
            local_11c8 = 1;
            local_11d0 = &local_e48;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,iVar11 / *(int *)(lVar17 + 0x80));
            FUN_1400826b4(lVar17);
            DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
            iVar11 = iVar11 + 1;
            lVar19 = lVar19 + 1;
          } while (lVar19 < 4);
          return;
        }
      }
    }
    param_1 = local_1170;
    if (((local_1184 + 0xe93a & 0xfffd) == 0) && (*(longlong *)(param_6 + 10) != 0)) {
      DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
      iVar11 = *(int *)(*(longlong *)(param_6 + 10) + 0xf8);
      if (iVar11 < 6) {
        DAT_14050be90 = DAT_14050be90 + 9.0;
        param_3 = (float)((int)param_3 + 4);
        local_1180 = param_3;
      }
      else if (iVar11 < 0xb) {
        param_3 = (float)((int)param_3 + 8);
        local_1180 = param_3;
      }
    }
  }
  uVar13 = (uint)uVar33;
  if (piVar35[0x16] == 9 || piVar35[0x16] == 10) {
    DAT_14050be8c = DAT_14050be8c + 1;
    *param_4 = *(float *)(param_1 + 0x160) + *param_4;
    param_4[1] = *(float *)(param_1 + 0x164) + param_4[1];
  }
  if (param_6 == (int *)0x0) goto LAB_1402b223f;
  iVar11 = piVar35[1];
  if (iVar11 == 0x28) {
    if (*(longlong *)(param_6 + 10) == 0) {
      bVar6 = 0x7f;
    }
    else {
      bVar6 = *(byte *)(*(longlong *)(param_6 + 10) + 0x78);
    }
    if (bVar6 < 0x80) {
      local_1160 = local_508;
      local_4f8 = 0;
      local_4f0 = 0;
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_508,false,0)
      ;
      FUN_140004e60(local_508,"game/amorkolg.rttex",0x13);
      uVar18 = FUN_1400a6e18();
      uVar18 = FUN_1400a5b5c(uVar18,local_288,local_508);
      uVar29 = FUN_140008a6c();
      lVar17 = FUN_14006970c(uVar29,uVar18,0);
      pbVar24 = local_288;
    }
    else {
      DAT_14050be8c = DAT_14050be8c + 1;
      local_1160 = local_4c8;
      local_4b8 = 0;
      local_4b0 = 0;
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_4c8,false,0)
      ;
      FUN_140004e60(local_4c8,"game/amorkasd.rttex",0x13);
      uVar18 = FUN_1400a6e18();
      uVar18 = FUN_1400a5b5c(uVar18,local_268,local_4c8);
      uVar29 = FUN_140008a6c();
      lVar17 = FUN_14006970c(uVar29,uVar18,0);
      pbVar24 = local_268;
    }
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(pbVar24);
    if (lVar17 == 0) {
      FUN_1400999a8("Error loading amork");
      DAT_14050be8c = DAT_14050be8c + 0x22;
      return;
    }
    FUN_1400824f4(lVar17,0x20,0x20);
    FUN_140080d10(lVar17,0);
    FUN_1402368b4(bVar6,local_10e4,&local_10e8);
    local_1010[0] = 0.0;
    local_1010[1] = 0.0;
    lVar19 = FUN_1401b4b80();
    local_e38 = *(float *)(lVar19 + 0x20);
    local_e34 = *(undefined4 *)(lVar19 + 0x24);
    local_1198 = &DAT_140409480;
    local_11a8 = (byte)local_1188;
    local_11b0 = local_1010;
    local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
    local_11c8 = 0;
    local_11d0 = &local_e38;
    local_11d8 = (float *)CONCAT44(local_11d8._4_4_,local_10e8);
    local_11c0 = (float)uVar13;
    goto LAB_1402b07eb;
  }
  if (param_7 == '\0') {
    if (iVar11 == 0x23) {
      DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
      fVar36 = (float)FUN_14009045c(2000);
      if (DAT_14050be90 < 65.2178) {
        DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
      }
      fVar45 = (float)FUN_14028ffcc();
      DAT_14050be90 = DAT_14050be90 + 8.0;
      lVar19 = FUN_1401b4b80();
      fVar31 = *(float *)(lVar19 + 0x20);
      fVar44 = *param_4;
      DAT_14050be90 = DAT_14050be90 + 7.0;
      lVar19 = FUN_1401b4b80();
      local_e24 = *(float *)(lVar19 + 0x24) * 16.0 + param_4[1];
      local_e28 = fVar31 * 16.0 + fVar44;
      lVar19 = FUN_1401b4b80();
      local_e18 = (1.9 - fVar45) * *(float *)(lVar19 + 0x20);
      local_e14 = (1.9 - fVar45) * *(float *)(lVar19 + 0x24);
      local_1198 = &DAT_140409480;
      local_11a8 = (byte)local_1188;
      local_11b0 = &local_e28;
      local_11b8 = (undefined ***)CONCAT44(local_11b8._4_4_,fVar36 * 10.0);
      local_11d0 = &local_e18;
      local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)param_3 / *(int *)(lVar17 + 0x80));
      local_11c0 = (float)uVar13;
      goto LAB_1402b0958;
    }
    if (iVar11 == 0x33) {
      uVar14 = 0;
      if (*(longlong *)(param_6 + 10) != 0) {
        uVar14 = FUN_1402970b0();
        DAT_14050be8c = DAT_14050be8c + 0x2b;
      }
      fVar44 = ((float)uVar14 / 1000.0) * 1.2 + 0.3;
      DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
      lVar19 = FUN_1401b4b80();
      fVar36 = *(float *)(lVar19 + 0x20);
      fVar31 = *param_4;
      lVar19 = FUN_1401b4b80();
      local_e04 = *(float *)(lVar19 + 0x24) * 32.0 + param_4[1];
      DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
      local_e08 = fVar36 * 16.0 + fVar31;
      lVar19 = FUN_1401b4b80();
      local_df8 = fVar44 * *(float *)(lVar19 + 0x20);
      local_df4 = fVar44 * *(float *)(lVar19 + 0x24);
      local_1190 = 0;
      local_1198 = &DAT_140409480;
      local_11a0 = 0;
      local_11a8 = (byte)local_1188;
      local_11b0 = &local_e08;
      local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
      local_11c8 = 2;
      local_11d0 = &local_df8;
      local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)param_3 / *(int *)(lVar17 + 0x80));
      local_11c0 = (float)uVar13;
      FUN_1400826b4(lVar17);
      fVar36 = 164.636;
      goto LAB_1402b8085;
    }
    sVar7 = FUN_140292ca0(param_6);
    if (((((sVar7 == 0x1476) || (sVar7 = FUN_140292ca0(param_6), sVar7 == 0x1622)) ||
         (sVar7 = FUN_140292ca0(param_6), sVar7 == 0x1902)) ||
        ((sVar7 = FUN_140292ca0(param_6), sVar7 == 0x1bcc ||
         (sVar7 = FUN_140292ca0(param_6), sVar7 == 0x214e)))) ||
       (sVar7 = FUN_140292ca0(param_6), sVar7 == 0x2208)) {
      lVar19 = FUN_1401b4b80();
      fVar36 = *(float *)(lVar19 + 0x20);
      fVar31 = *param_4;
      lVar19 = FUN_1401b4b80();
      fVar44 = *(float *)(lVar19 + 0x24);
      fVar45 = param_4[1];
      uVar34 = 3;
      sVar7 = FUN_140292ca0(param_6);
      uVar12 = uVar34;
      if (sVar7 == 0x1902) {
        uVar12 = 2;
      }
      sVar7 = FUN_140292ca0(param_6);
      if (sVar7 == 0x1bcc) {
        uVar12 = uVar34;
      }
      sVar7 = FUN_140292ca0(param_6);
      if (sVar7 == 0x214e) {
        uVar12 = 0;
      }
      sVar7 = FUN_140292ca0(param_6);
      if (sVar7 == 0x2208) {
        uVar12 = uVar34;
      }
      iVar11 = FUN_140253ba8(param_6);
      if (iVar11 < 0x5dd) {
        FUN_140253ba8(param_6);
      }
      else {
        FUN_140253ba8(param_6);
      }
      if ((char)param_6[0x13] != '\0') {
        *(undefined1 *)(param_6 + 0x13) = 0;
        DAT_14050be8c = DAT_14050be8c + 9;
        uVar8 = FUN_140292ca0(param_6);
        lVar19 = FUN_1400a20d8();
        lVar19 = *(longlong *)(lVar19 + 8);
        local_2b8 = 0;
        local_2b0 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (local_2c8,false,0);
        FUN_140004d38(local_2c8,(ulonglong)uVar8 * 0x378 + lVar19 + 0xe8,0,0xffffffffffffffff);
        DAT_14050be90 = DAT_14050be90 + 260545.0;
        if (local_2b8 != 0) {
          local_1160 = local_528;
          local_518 = 0;
          local_510 = 0;
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                    (local_528,false,0);
          FUN_140004d38(local_528,local_2c8,0,0xffffffffffffffff);
          uVar18 = FUN_14028f8e4(param_6,local_4a8);
          uVar29 = FUN_1400a6e70();
          FUN_1401a8bf8(uVar29,uVar18,local_528);
        }
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_2c8);
      }
      local_d68 = fVar36 * 16.0 + fVar31;
      local_d64 = fVar44 * 16.0 + fVar45;
      lVar19 = FUN_1401b4b80();
      local_d58 = *(float *)(lVar19 + 0x20);
      local_d54 = *(undefined4 *)(lVar19 + 0x24);
      local_11a8 = (byte)local_1188;
      local_11b0 = &local_d68;
      local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
      local_11d0 = &local_d58;
      local_11d8 = (float *)CONCAT44(local_11d8._4_4_,uVar12);
      local_11c0 = (float)uVar13;
    }
    else {
      sVar7 = FUN_140292ca0(param_6);
      if (sVar7 == 0x1d64) {
        iVar11 = FUN_140253ba8(param_6);
        if (0 < iVar11) {
          lVar19 = FUN_1401b4b80();
          fVar36 = *(float *)(lVar19 + 0x20) * 16.0 + *param_4;
          lVar19 = FUN_1401b4b80();
          fVar31 = *(float *)(lVar19 + 0x24) * 16.0 + param_4[1];
          iVar11 = FUN_140253ba8(param_6);
          if (0 < iVar11) {
            FUN_140253ba8(param_6);
          }
          local_de8 = fVar36;
          local_de4 = fVar31;
          lVar19 = FUN_1401b4b80();
          local_dd8 = *(undefined4 *)(lVar19 + 0x20);
          local_dd4 = *(undefined4 *)(lVar19 + 0x24);
          FUN_1401b4b80();
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          uVar30 = (undefined1)local_1188;
          local_11b0 = &local_de8;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c8 = 1;
          local_11d0 = (float *)&local_dd8;
          local_11d8._0_4_ = 10;
          local_11c0 = (float)uVar13;
          local_11a8 = uVar30;
          FUN_1400826b4(lVar17);
          DAT_14050be8c = DAT_14050be8c + 0x54;
          local_dc8 = fVar36;
          local_dc4 = fVar31;
          lVar19 = FUN_1401b4b80();
          local_db8 = *(undefined4 *)(lVar19 + 0x20);
          local_db4 = *(undefined4 *)(lVar19 + 0x24);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          local_11b0 = &local_dc8;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c8 = 1;
          local_11d0 = (float *)&local_db8;
          local_11d8 = (float *)CONCAT44(local_11d8._4_4_,9);
          local_11c0 = (float)uVar13;
          local_11a8 = uVar30;
          FUN_1400826b4(lVar17);
          DAT_14050be90 = DAT_14050be90 + 13828.3;
          return;
        }
        DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
      }
      sVar7 = FUN_140292ca0(param_6);
      if (sVar7 != 0x1c76) goto LAB_1402b1355;
      DAT_14050be90 = DAT_14050be90 + 171362.0;
      lVar19 = FUN_1401b4b80();
      fVar36 = *(float *)(lVar19 + 0x20) * 16.0 + *param_4;
      lVar19 = FUN_1401b4b80();
      fVar31 = *(float *)(lVar19 + 0x24) * 16.0 + param_4[1];
      sVar7 = FUN_140292ca0(param_6);
      iVar11 = 3;
      if (sVar7 == 0x1c76) {
        iVar11 = 0xd;
      }
      iVar15 = FUN_140253ba8(param_6);
      if (0 < iVar15) {
        DAT_14050be90 = DAT_14050be90 + 1323.33;
        FUN_140253ba8(param_6);
      }
      if ((char)param_6[0x13] != '\0') {
        DAT_14050be90 = DAT_14050be90 + 4.0;
        *(undefined1 *)(param_6 + 0x13) = 0;
        uVar8 = FUN_140292ca0(param_6);
        lVar19 = FUN_1400a20d8();
        lVar19 = *(longlong *)(lVar19 + 8);
        local_2d8 = 0;
        local_2d0 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (local_2e8,false,0);
        FUN_140004d38(local_2e8,(ulonglong)uVar8 * 0x378 + lVar19 + 0xe8,0,0xffffffffffffffff);
        if (local_2d8 != 0) {
          local_1160 = local_4e8;
          local_4d8 = 0;
          local_4d0 = 0;
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                    (local_4e8,false,0);
          FUN_140004d38(local_4e8,local_2e8,0,0xffffffffffffffff);
          uVar18 = FUN_14028f8e4(param_6,local_438);
          uVar29 = FUN_1400a6e70();
          FUN_1401a8bf8(uVar29,uVar18,local_4e8);
        }
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_2e8);
      }
      local_da8 = fVar36;
      local_da4 = fVar31;
      lVar19 = FUN_1401b4b80();
      local_d98 = *(undefined4 *)(lVar19 + 0x20);
      local_d94 = *(undefined4 *)(lVar19 + 0x24);
      FUN_1401b4b80();
      local_1190 = 0;
      local_1198 = &DAT_140409480;
      local_11a0 = 0;
      uVar30 = (undefined1)local_1188;
      local_11b0 = &local_da8;
      local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
      local_11c8 = 1;
      local_11d0 = (float *)&local_d98;
      local_11c0 = (float)uVar13;
      local_11a8 = uVar30;
      local_11d8._0_4_ = iVar11 + 1;
      FUN_1400826b4(lVar17);
      local_d88 = fVar36;
      local_d84 = fVar31;
      lVar19 = FUN_1401b4b80();
      local_d78 = *(float *)(lVar19 + 0x20);
      local_d74 = *(undefined4 *)(lVar19 + 0x24);
      local_11b0 = &local_d88;
      local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
      local_11d0 = &local_d78;
      local_11d8 = (float *)CONCAT44(local_11d8._4_4_,iVar11);
      local_11c0 = (float)uVar13;
      local_11a8 = uVar30;
    }
LAB_1402b126a:
    local_1198 = &DAT_140409480;
  }
  else {
    if (((iVar11 != 0x16) || (piVar35[0x19] != 5)) || ((*(ushort *)(param_6 + 2) & 0x100) == 0)) {
LAB_1402b1355:
      sVar7 = FUN_140292ca0(param_6);
      if ((((((sVar7 == 0x1516) || (sVar7 = FUN_140292ca0(param_6), sVar7 == 0x155e)) ||
            (sVar7 = FUN_140292ca0(param_6), sVar7 == 0x1560)) ||
           ((sVar7 = FUN_140292ca0(param_6), sVar7 == 0x1562 ||
            (sVar7 = FUN_140292ca0(param_6), sVar7 == 0x1564)))) ||
          (sVar7 = FUN_140292ca0(param_6), sVar7 == 0x1566)) && (param_5 == 0.0)) {
        DAT_14050be8c = DAT_14050be8c + 1;
        cVar5 = FUN_140292a68(param_6);
        if ((cVar5 != '\0') || (*param_6 == -1)) {
          iVar11 = FUN_14008c41c(5);
          *param_6 = iVar11;
        }
        lVar19 = FUN_1401b4b80();
        fVar36 = *(float *)(lVar19 + 0x20) * 16.0 + *param_4;
        lVar19 = FUN_1401b4b80();
        fVar31 = *(float *)(lVar19 + 0x24) * 16.0 + param_4[1];
        DAT_14050be90 = DAT_14050be90 + 262962.0;
        lVar19 = FUN_1400a20d8();
        lVar19 = *(longlong *)(lVar19 + 8);
        DAT_14050be8c = DAT_14050be8c + 0x46;
        sVar7 = FUN_140292ca0(param_6);
        if (sVar7 == 0x155e) {
          *param_6 = 0;
          DAT_14050be8c = DAT_14050be8c + 1;
        }
        sVar7 = FUN_140292ca0(param_6);
        if (sVar7 == 0x1560) {
          *param_6 = 1;
          DAT_14050be90 = DAT_14050be90 + -17391.9;
        }
        sVar7 = FUN_140292ca0(param_6);
        if (sVar7 == 0x1562) {
          iVar11 = FUN_1402d3d58();
          if (iVar11 % 100 == 6) {
            DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
          }
          *param_6 = 2;
        }
        sVar7 = FUN_140292ca0(param_6);
        if (sVar7 == 0x1564) {
          *param_6 = 3;
          iVar11 = FUN_1402d3d58();
          if (iVar11 % 100 == 0x20) {
            DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
          }
        }
        sVar7 = FUN_140292ca0(param_6);
        if (sVar7 == 0x1566) {
          *param_6 = 4;
        }
        local_d28 = fVar36;
        local_d24 = fVar31;
        lVar20 = FUN_1401b4b80();
        local_d18 = *(undefined4 *)(lVar20 + 0x20);
        local_d14 = *(undefined4 *)(lVar20 + 0x24);
        local_1190 = 0;
        local_1198 = &DAT_140409480;
        local_11a0 = 0;
        uVar30 = (undefined1)local_1188;
        local_11b0 = &local_d28;
        local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
        local_11c0 = -NAN;
        local_11c8 = 1;
        local_11d0 = (float *)&local_d18;
        local_11a8 = uVar30;
        local_11d8._0_4_ = (uint)*(byte *)(lVar19 + 0x4924b1);
        FUN_1400826b4(lVar17);
        uVar18 = FUN_1400a2050();
        uVar12 = FUN_1400077e8(uVar18);
        uVar13 = FUN_140008a88(uVar12);
        if ((uint)param_6[0xf] <= uVar13) {
          return;
        }
        local_d08 = fVar36;
        local_d04 = fVar31;
        lVar20 = FUN_1401b4b80();
        local_cf8 = *(undefined4 *)(lVar20 + 0x20);
        local_cf4 = *(undefined4 *)(lVar20 + 0x24);
        local_1190 = 0;
        local_1198 = &DAT_140409480;
        local_11a0 = 0;
        local_11b0 = &local_d08;
        local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
        local_11c0 = -NAN;
        local_11c8 = 1;
        local_11d0 = (float *)&local_cf8;
        local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(uint)*(byte *)(lVar19 + 0x4924b1));
        local_11a8 = uVar30;
        FUN_1400826b4(lVar17);
        fVar36 = 140.076;
        goto LAB_1402b8085;
      }
      if (param_7 == '\0') {
        sVar7 = FUN_140292ca0(param_6);
        if (sVar7 == 0x1478) {
          lVar19 = FUN_1401b4b80();
          fVar36 = *(float *)(lVar19 + 0x20);
          fVar31 = *param_4;
          lVar19 = FUN_1401b4b80();
          fVar44 = *(float *)(lVar19 + 0x24);
          fVar45 = param_4[1];
          iVar11 = FUN_140253ba8(param_6);
          if (0 < iVar11) {
            uVar18 = FUN_1400a2050();
            uVar12 = FUN_1400077e8(uVar18);
            FUN_140008a88(uVar12);
          }
          local_ce8 = fVar36 * 16.0 + fVar31;
          local_ce4 = fVar44 * 16.0 + fVar45;
          lVar19 = FUN_1401b4b80();
          local_cd8 = *(undefined4 *)(lVar19 + 0x20);
          local_cd4 = *(undefined4 *)(lVar19 + 0x24);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          local_11a8 = (byte)local_1188;
          local_11b0 = &local_ce8;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c8 = 1;
          local_11d0 = (float *)&local_cd8;
          local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(uint)*(byte *)((longlong)piVar35 + 0x61))
          ;
          local_11c0 = (float)uVar13;
          FUN_1400826b4(lVar17);
          goto LAB_1402b17f4;
        }
        uVar9 = FUN_140292ca0(param_6);
        cVar5 = FUN_14027cd94(uVar9);
        if (cVar5 != '\0') {
          lVar19 = FUN_1401b4b80();
          fVar36 = *(float *)(lVar19 + 0x20);
          fVar31 = *param_4;
          lVar19 = FUN_1401b4b80();
          fVar44 = *(float *)(lVar19 + 0x24);
          fVar45 = param_4[1];
          uVar18 = FUN_1400a2050();
          uVar12 = FUN_1400077e8(uVar18);
          FUN_140008a88(uVar12);
          local_cc8 = fVar36 * 16.0 + fVar31;
          local_cc4 = fVar44 * 16.0 + fVar45;
          lVar19 = FUN_1401b4b80();
          local_cb8 = *(undefined4 *)(lVar19 + 0x20);
          local_cb4 = *(undefined4 *)(lVar19 + 0x24);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          local_11a8 = (byte)local_1188;
          local_11b0 = &local_cc8;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c8 = 1;
          local_11d0 = (float *)&local_cb8;
          local_11c0 = (float)uVar13;
          local_11d8._0_4_ = (uint)*(byte *)((longlong)piVar35 + 0x61);
          FUN_1400826b4(lVar17);
          if (param_6[0xe] == 0) {
            return;
          }
          lVar17 = FUN_1400a2050();
          if (*(uint *)(lVar17 + 0x2ec) < (uint)param_6[0xe]) {
            return;
          }
          iVar11 = piVar35[0x43];
          lVar17 = FUN_1400a2050();
          if ((uint)(param_6[0xe] + iVar11) < *(uint *)(lVar17 + 0x2ec)) {
            return;
          }
          sVar7 = FUN_140292ca0(param_6);
          if (sVar7 != 0x149a) {
            if (sVar7 != 0x1b52) {
              return;
            }
            FUN_14028f920(param_6,local_1088);
            lVar17 = FUN_1401b4b9c();
            local_11c0 = 0.0;
            local_11c8 = 0;
            local_11d0 = (float *)CONCAT44(local_11d0._4_4_,0x45da9000);
            local_11d8 = (float *)((ulonglong)local_11d8._4_4_ << 0x20);
            FUN_14019a410(lVar17 + 200,0x61);
            param_6[0xe] = 0;
            DAT_14050be90 = DAT_14050be90 + 172683.0;
            return;
          }
          local_1160 = local_408;
          uVar18 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             (local_408,"game/tiles_page9.rttex");
          uVar29 = FUN_1400a6e18();
          uVar18 = FUN_1400a5b5c(uVar29,local_248,uVar18);
          uVar29 = FUN_140008a6c();
          lVar17 = FUN_14006970c(uVar29,uVar18,0);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248);
          if (lVar17 == 0) {
            return;
          }
          DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
          FUN_1400904a4(2000);
          DAT_14050be8c = DAT_14050be8c + 0x52;
          local_ca8 = 0;
          local_ca4 = 0;
          lVar19 = FUN_1401b4b80();
          local_c98 = *(undefined4 *)(lVar19 + 0x20);
          local_c94 = *(undefined4 *)(lVar19 + 0x24);
          FUN_1401b4b80();
          FUN_1401b4b80();
          local_1190 = 0;
          local_1198 = (undefined *)0x0;
          local_11a0 = 0;
          local_11a8 = 0;
          local_11b0 = (float *)&local_ca8;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c0 = -NAN;
          local_11c8 = 0;
          local_11d0 = (float *)&local_c98;
          local_11d8 = (float *)CONCAT44(local_11d8._4_4_,5);
          FUN_1400826b4(lVar17);
          DAT_14050be90 = DAT_14050be90 + 8.0;
          return;
        }
        sVar7 = FUN_140292ca0(param_6);
        if (sVar7 == 0x1652) {
          lVar19 = FUN_1401b4b80();
          fVar36 = *(float *)(lVar19 + 0x20);
          fVar31 = *param_4;
          DAT_14050be8c = DAT_14050be8c + 1;
          lVar19 = FUN_1401b4b80();
          fVar44 = *(float *)(lVar19 + 0x24);
          fVar45 = param_4[1];
          uVar18 = FUN_1400a6e70();
          lVar19 = FUN_1401a9618(uVar18);
          if (lVar19 != 0) {
            uVar18 = FUN_1400a6e70();
            FUN_1401a9618(uVar18);
          }
          local_c88 = fVar36 * 16.0 + fVar31;
          local_c84 = fVar44 * 16.0 + fVar45;
          lVar19 = FUN_1401b4b80();
          local_c78 = *(float *)(lVar19 + 0x20);
          local_c74 = *(undefined4 *)(lVar19 + 0x24);
          local_11a8 = (byte)local_1188;
          local_11b0 = &local_c88;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11d0 = &local_c78;
          local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(uint)*(byte *)((longlong)piVar35 + 0x61))
          ;
          local_11c0 = (float)uVar13;
          goto LAB_1402b126a;
        }
        sVar7 = FUN_140292ca0(param_6);
        if (sVar7 != 0x14f4) {
          cVar5 = FUN_14028eddc(param_6);
          if (cVar5 != '\0') {
            iVar11 = param_6[0x1c];
            uVar18 = FUN_1400a2050();
            uVar12 = FUN_1400077e8(uVar18);
            iVar15 = FUN_140008a88(uVar12);
            local_117c = (float)(iVar15 - iVar11);
            FUN_140292ca0(param_6);
            uVar18 = FUN_1400a20d8();
            lVar19 = FUN_140278860(uVar18);
            if ((((uint)local_117c < 0xc9) || (*(int *)(lVar19 + 0x10c) + 200U < (uint)local_117c))
               && ((~(*(byte *)(param_6 + 2) >> 6) & 1) != 0)) {
              param_3 = (float)((int)param_3 + 2);
              local_1180 = param_3;
            }
          }
          goto LAB_1402b1f9b;
        }
        DAT_14050be90 = DAT_14050be90 + 1.0;
        lVar19 = FUN_1401b4b80();
        fVar31 = *(float *)(lVar19 + 0x20) * 16.0 + *param_4;
        lVar19 = FUN_1401b4b80();
        fVar36 = *(float *)(lVar19 + 0x24) * 16.0 + param_4[1];
        DAT_14050be90 = DAT_14050be90 + 230103.0;
        local_c68 = fVar31;
        local_c64 = fVar36;
        lVar19 = FUN_1401b4b80();
        local_c58 = *(undefined4 *)(lVar19 + 0x20);
        local_c54 = *(undefined4 *)(lVar19 + 0x24);
        local_1190 = 0;
        local_1198 = &DAT_140409480;
        local_11a0 = 0;
        uVar30 = (undefined1)local_1188;
        local_11b0 = &local_c68;
        local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
        local_11c8 = 1;
        local_11d0 = (float *)&local_c58;
        local_11c0 = (float)uVar13;
        local_11a8 = uVar30;
        local_11d8._0_4_ = (uint)*(byte *)((longlong)piVar35 + 0x61);
        FUN_1400826b4(lVar17);
        uVar18 = FUN_1400a2050();
        uVar12 = FUN_1400077e8(uVar18);
        uVar14 = FUN_140008a88(uVar12);
        if ((uint)param_6[0xf] <= uVar14) {
          return;
        }
        local_c48 = fVar31;
        local_c44 = fVar36;
        lVar19 = FUN_1401b4b80();
        local_c38 = *(float *)(lVar19 + 0x20);
        local_c34 = *(undefined4 *)(lVar19 + 0x24);
        FUN_1401b4b80();
        local_11b0 = &local_c48;
        local_11d0 = &local_c38;
        local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(uint)*(byte *)((longlong)piVar35 + 0x61));
        local_11a8 = uVar30;
        goto LAB_1402b134d;
      }
      uVar8 = *(ushort *)((longlong)param_6 + 6);
      lVar19 = FUN_1400a20d8();
      if (*(int *)((ulonglong)uVar8 * 0x378 + *(longlong *)(lVar19 + 8)) == 0x148a) {
        lVar19 = FUN_1401b4b80();
        fVar36 = *(float *)(lVar19 + 0x20);
        fVar31 = *param_4;
        DAT_14050be90 = DAT_14050be90 + 7.0;
        lVar19 = FUN_1401b4b80();
        fVar44 = *(float *)(lVar19 + 0x24);
        fVar45 = param_4[1];
        DAT_14050be8c = DAT_14050be8c + 1;
        uVar18 = FUN_1400a2050();
        uVar12 = FUN_1400077e8(uVar18);
        FUN_140008a88(uVar12);
        local_c28 = fVar36 * 16.0 + fVar31;
        local_c24 = fVar44 * 16.0 + fVar45;
        lVar19 = FUN_1401b4b80();
        local_c18 = *(float *)(lVar19 + 0x20);
        local_c14 = *(undefined4 *)(lVar19 + 0x24);
        uVar14 = (uint)*(byte *)((longlong)piVar35 + 0x61);
        local_11a8 = (byte)local_1188;
        local_11b0 = &local_c28;
        local_11d0 = &local_c18;
        goto LAB_1402b1344;
      }
LAB_1402b1f9b:
      cVar5 = FUN_14028ee1c();
      if (cVar5 != '\0') {
        DAT_14050be8c = DAT_14050be8c + 1;
        lVar19 = *(longlong *)(param_6 + 10);
        if (lVar19 == 0) {
LAB_1402b2127:
          if (param_7 != '\0') goto LAB_1402b223f;
        }
        else {
          if (*(int *)(lVar19 + 0x138) < 1) {
            DAT_14050be90 = DAT_14050be90 + 1.0;
            param_6[0x16] = 0;
            goto LAB_1402b2127;
          }
          if (param_6[0x16] == 0) {
            uVar18 = FUN_1400a2050();
            uVar12 = FUN_1400077e8(uVar18);
            iVar11 = FUN_140008a88(uVar12);
            param_6[0x16] = iVar11;
            DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
          }
          uVar18 = FUN_1400a2050();
          FUN_1400077e8(uVar18);
          iVar11 = FUN_140008a88();
          local_10dc = 0x3f800000;
          local_10e0 = 0;
          local_10d8 = (float)(iVar11 - param_6[0x16]) / (float)*(int *)(lVar19 + 0x138);
          fVar36 = (float)FUN_14008c4c4();
          if (param_7 != '\0') goto LAB_1402b223f;
          uVar13 = (((int)(longlong)(float)(uVar33 >> 0x18) * 0x100 +
                    (int)(longlong)(float)(uVar33 >> 0x10 & 0xff)) * 0x100 +
                   (int)(longlong)(float)(uVar33 >> 8 & 0xff)) * 0x100 + (int)(longlong)fVar36;
          local_1150 = (ulonglong)uVar13;
        }
        if ((~(*(byte *)(param_6 + 2) >> 6) & 1) == 0) {
          DAT_14050be8c = DAT_14050be8c + 0x25;
          lVar19 = FUN_1400a6e18();
          DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
          param_3 = (float)((int)param_3 + 2U + (*(uint *)(lVar19 + 0x2ec) / 200 & 1));
          local_1180 = param_3;
        }
        else {
          local_1160 = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)
                        (param_6 + 10);
          if (local_1160 != (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0)
          {
            iVar11 = param_6[0x1c];
            uVar18 = FUN_1400a2050();
            uVar12 = FUN_1400077e8(uVar18);
            iVar15 = FUN_140008a88(uVar12);
            DAT_14050be90 = DAT_14050be90 + 132105.0;
            if (*(int *)(local_1160 + 0x130) - 600U < (uint)(iVar15 - iVar11)) {
              DAT_14050be90 = DAT_14050be90 + 131871.0;
              param_3 = (float)((int)param_3 + 1);
              local_1180 = param_3;
            }
          }
        }
      }
LAB_1402b223f:
      piVar25 = (int *)0x0;
      if (piVar35[0x16] == 0x2c) {
        DAT_14050be8c = DAT_14050be8c + DAT_14050be88 * -2 + 1 + (int)DAT_14050be90 * -2;
        fVar36 = (float)((int)param_3 % *(int *)(lVar17 + 0x80)) * 32.0;
        iVar11 = *(int *)(lVar17 + 0x80);
        if (piVar35[0x43] < 1) {
          DAT_14050be8c = DAT_14050be8c + 0x21;
          iVar15 = piVar35[0x43];
          uVar18 = FUN_1400a2050();
          uVar12 = FUN_1400077e8(uVar18);
          uVar33 = FUN_140008a88(uVar12);
          fVar31 = 32.0 - ((float)((uVar33 & 0xffffffff) % (ulonglong)(uint)-iVar15) * 32.0) /
                          (float)-iVar15;
        }
        else {
          uVar14 = piVar35[0x43];
          uVar18 = FUN_1400a2050();
          uVar12 = FUN_1400077e8(uVar18);
          uVar33 = FUN_140008a88(uVar12);
          fVar31 = ((float)((uVar33 & 0xffffffff) % (ulonglong)uVar14) * 32.0) / (float)(int)uVar14;
        }
        fVar31 = (float)((int)param_3 / iVar11) * 32.0 + fVar31;
        DAT_14050be8c = DAT_14050be8c + 1;
        *(undefined4 *)(lVar17 + 0x3c) = 1;
        DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
        lVar19 = FUN_1401b4b80();
        local_c08 = *(undefined4 *)(lVar19 + 0x20);
        local_c04 = *(undefined4 *)(lVar19 + 0x24);
        local_11b0 = (float *)&DAT_140409480;
        local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffffffffff00);
        local_11c0 = (float)CONCAT31(local_11c0._1_3_,(char)local_1188);
        local_11d0 = (float *)((ulonglong)local_11d0 & 0xffffffff00000000);
        local_11d8 = (float *)&local_c08;
        local_11c8 = uVar13;
        local_f90 = fVar36;
        local_f8c = fVar31;
        local_f88 = fVar36 + 32.0;
        local_f84 = fVar31 + 32.0;
        FUN_140082a40(lVar17);
        *(undefined4 *)(lVar17 + 0x3c) = 2;
        return;
      }
      if (param_7 != '\0') goto LAB_1402b3b89;
      if (param_6 != (int *)0x0) {
        if ((piVar35[1] == 0x6f) && (lVar19 = *(longlong *)(param_6 + 10), lVar19 != 0)) {
          if ((*(char *)(lVar19 + 8) == '>') || (*(char *)(lVar19 + 8) == 'G')) {
            piVar25 = *(int **)(lVar19 + 0xd0);
          }
          lVar19 = FUN_1401b4b80();
          fVar36 = *(float *)(lVar19 + 0x20) * 16.0 + *param_4;
          if (DAT_14050be90 < 195.718) {
            DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
          }
          lVar19 = FUN_1401b4b80();
          fVar31 = *(float *)(lVar19 + 0x24) * 16.0 + param_4[1];
          lVar19 = FUN_1400a2050();
          uVar14 = *(uint *)(lVar19 + 0x2ec) / 200;
          if (*piVar25 != 0) {
            iVar11 = *piVar25;
            uVar18 = FUN_1400a2050();
            uVar12 = FUN_1400077e8(uVar18);
            iVar15 = FUN_140008a88(uVar12);
            FUN_140091658((iVar11 * 10) % 600 + 1000,iVar11 * 10 + iVar15);
            fVar44 = (float)FUN_1400904ec();
            local_1128 = CONCAT44(fVar44 * 3.0 + 8.0,0x41000000);
            pfVar21 = (float *)FUN_14028f920(param_6,local_478);
            local_10bc = pfVar21[1] - 9.0;
            local_10c0 = *pfVar21 - 8.0;
            local_1148 = CONCAT44(local_10bc,local_10c0);
            local_10c8 = WorldObject::vftable;
            local_10b4 = 0;
            local_10ac = 0;
            local_10b8 = (uint)CONCAT12(1,(short)*piVar25);
            local_11a0 = 0;
            local_11a8 = 0;
            local_11b0 = (float *)((ulonglong)local_11b0 & 0xffffffffffffff00);
            local_11b8 = &local_10c8;
            local_11c0 = 0.0;
            local_11c8 = local_11c8 & 0xffffff00;
            local_11d0 = (float *)CONCAT44(local_11d0._4_4_,0x3f800000);
            local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
            FUN_1402b8488(local_1170,*piVar25,&local_1148,&local_1128);
            FUN_14029e150(&local_10c8);
          }
          local_bf8 = fVar36;
          local_bf4 = fVar31;
          lVar19 = FUN_1401b4b80();
          local_be8 = *(undefined4 *)(lVar19 + 0x20);
          local_be4 = *(undefined4 *)(lVar19 + 0x24);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          uVar30 = (undefined1)local_1188;
          local_11b0 = &local_bf8;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c8 = 1;
          local_11d0 = (float *)&local_be8;
          local_11c0 = (float)uVar13;
          local_11a8 = uVar30;
          local_11d8._0_4_ = (uint)*(byte *)((longlong)piVar35 + 0x61);
          FUN_1400826b4();
          DAT_14050be8c = DAT_14050be8c + 0x54;
          if (*piVar25 != 0) {
            if (*(char *)((longlong)piVar25 + 9) == '\0') {
              local_bb8 = fVar36;
              local_bb4 = fVar31;
              lVar19 = FUN_1401b4b80();
              local_ba8 = *(undefined4 *)(lVar19 + 0x20);
              local_ba4 = *(undefined4 *)(lVar19 + 0x24);
              local_1190 = 0;
              local_1198 = &DAT_140409480;
              local_11a0 = 0;
              local_11b0 = &local_bb8;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11c8 = 1;
              local_11d0 = (float *)&local_ba8;
              local_11d8._0_4_ = (uint)*(byte *)((longlong)piVar35 + 0x61);
              local_11c0 = (float)uVar13;
              local_11a8 = uVar30;
              FUN_1400826b4(lVar17,1,&DAT_140409480,*(byte *)(piVar35 + 0x18) + 1);
              DAT_14050be8c = DAT_14050be8c + 1;
            }
            else {
              local_bd8 = fVar36;
              local_bd4 = fVar31;
              lVar19 = FUN_1401b4b80();
              local_bc8 = *(undefined4 *)(lVar19 + 0x20);
              local_bc4 = *(undefined4 *)(lVar19 + 0x24);
              local_1190 = 0;
              local_1198 = &DAT_140409480;
              local_11a0 = 0;
              local_11b0 = &local_bd8;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11c8 = 1;
              local_11d0 = (float *)&local_bc8;
              local_11d8._0_4_ = (uint)*(byte *)((longlong)piVar35 + 0x61);
              local_11c0 = (float)uVar13;
              local_11a8 = uVar30;
              FUN_1400826b4(lVar17);
            }
            if ((char)piVar25[2] != '\0') {
              local_1140 = 6;
              if ((*piVar35 - 0x1b22U & 0xfffffffd) == 0) {
                local_1140 = 2;
              }
              local_b98 = fVar36;
              local_b94 = fVar31;
              lVar19 = FUN_1401b4b80();
              local_b88 = *(undefined4 *)(lVar19 + 0x20);
              local_b84 = *(undefined4 *)(lVar19 + 0x24);
              local_1190 = 0;
              local_1198 = &DAT_140409480;
              local_11a0 = 0;
              local_11b0 = &local_b98;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11c8 = 1;
              local_11d0 = (float *)&local_b88;
              local_11d8._0_4_ = (uint)*(byte *)((longlong)piVar35 + 0x61);
              local_11c0 = (float)uVar13;
              local_11a8 = uVar30;
              FUN_1400826b4(lVar17);
            }
          }
          if (((*(int *)(*(longlong *)(param_6 + 10) + 0x7c) + -0x19 < piVar25[1]) &&
              (piVar25[1] != 0)) && ((uVar14 & 1) == 0)) {
            DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
            local_b78 = fVar36;
            local_b74 = fVar31;
            lVar19 = FUN_1401b4b80();
            local_b68 = *(undefined4 *)(lVar19 + 0x20);
            local_b64 = *(undefined4 *)(lVar19 + 0x24);
            local_1190 = 0;
            local_1198 = &DAT_140409480;
            local_11a0 = 0;
            local_11b0 = &local_b78;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11c8 = 1;
            local_11d0 = (float *)&local_b68;
            local_11d8._0_4_ = (uint)*(byte *)((longlong)piVar35 + 0x61);
            local_11c0 = (float)uVar13;
            local_11a8 = uVar30;
            FUN_1400826b4(lVar17);
          }
          if ((*piVar35 == 0x1b22) || (*piVar35 == 0x1b24)) {
            if (piVar25[1] != 0) {
              return;
            }
            if (*piVar25 == 0) {
              return;
            }
            if ((uVar14 & 1) != 0) {
              return;
            }
            local_b38 = fVar36;
            local_b34 = fVar31;
            lVar19 = FUN_1401b4b80();
            local_b28 = *(float *)(lVar19 + 0x20);
            local_b24 = *(undefined4 *)(lVar19 + 0x24);
            local_11b0 = &local_b38;
            local_11d0 = &local_b28;
          }
          else {
            if (piVar25[1] != 0) {
              return;
            }
            if (*piVar25 == 0) {
              return;
            }
            if (*(char *)((longlong)piVar25 + 9) == '\0') {
              return;
            }
            if ((uVar14 & 1) != 0) {
              return;
            }
            local_b58 = fVar36;
            local_b54 = fVar31;
            lVar19 = FUN_1401b4b80();
            local_b48 = *(float *)(lVar19 + 0x20);
            local_b44 = *(undefined4 *)(lVar19 + 0x24);
            local_11b0 = &local_b58;
            local_11d0 = &local_b48;
          }
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11a8 = uVar30;
        }
        else {
          cVar5 = FUN_14027dfb0();
          if ((cVar5 == '\0') || (*(longlong *)(param_6 + 10) == 0)) {
            if ((piVar35[1] == 0x31) && (*(longlong *)(param_6 + 10) != 0)) {
              lVar19 = FUN_1400a2050();
              local_1140 = *(uint *)(lVar19 + 0x2ec);
              local_a38 = 0;
              local_a34 = 0;
              lVar19 = FUN_1401b4b80();
              local_a28 = *(undefined4 *)(lVar19 + 0x20);
              local_a24 = *(undefined4 *)(lVar19 + 0x24);
              local_1190 = 0;
              local_1198 = &DAT_140409480;
              local_11a0 = 0;
              uVar30 = (undefined1)local_1188;
              local_11b0 = (float *)&local_a38;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11c8 = 0;
              local_11d0 = (float *)&local_a28;
              local_11c0 = (float)uVar13;
              local_11a8 = uVar30;
              local_11d8._0_4_ = (int)param_3 / *(int *)(lVar17 + 0x80);
              FUN_1400826b4(lVar17);
              puVar23 = (undefined4 *)FUN_14028f920(param_6,local_480);
              lVar19 = local_1170;
              *(undefined4 *)(local_1170 + 0x1398) = *puVar23;
              *(undefined4 *)(local_1170 + 0x139c) = puVar23[1];
              DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
              *(float *)(local_1170 + 0x139c) = *(float *)(local_1170 + 0x139c) + 14.0;
              DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
              *(undefined1 *)(local_1170 + 0x13cd) = uVar30;
              lVar17 = local_1170 + 0x168;
              FUN_1400b7ab4(lVar17,*(undefined8 *)(*(longlong *)(param_6 + 10) + 0xb0));
              *(undefined1 *)(lVar19 + 0x1438) = 0x19;
              DAT_14050be90 = DAT_14050be90 + 4.0;
              *(undefined4 *)(lVar19 + 0x14c0) = 0;
              *(undefined4 *)(lVar19 + 0x1378) = 0xe6e6e6ff;
              if (*piVar35 == 0x1846) {
                DAT_14050be8c = DAT_14050be8c + 1;
                *(undefined1 *)(lVar19 + 0x1438) = 0;
                DAT_14050be8c = DAT_14050be8c + 0x52;
                *(undefined4 *)(lVar19 + 0x14c0) = 0;
                *(uint *)(lVar19 + 0x1378) =
                     (-(uint)(((ulonglong)local_1140 / 0x32 & 1) != 0) & 0x2cffffc4) + 0xd2aa14b4;
              }
              if (*(short *)(lVar19 + 0x17c) == 0) {
                *(undefined4 *)(lVar19 + 0x137c) = *(undefined4 *)(lVar19 + 0x1378);
              }
              *(undefined4 *)(lVar19 + 0x138c) = 0;
              uVar12 = *(undefined4 *)(*(longlong *)(param_6 + 10) + 0x70);
              if ((char)uVar12 != -1) {
                uVar12 = 0xffffffff;
              }
              *(undefined4 *)(lVar19 + 5000) = uVar12;
              FUN_1400b8080(lVar17,local_1120,lVar17);
              fVar36 = (float)FUN_1400ac9f4(lVar17,0);
              local_111c = local_111c + fVar36;
              local_a18 = 0x3f800000;
              local_a14 = 0x3f800000;
              uVar18 = FUN_1400f0780();
              local_11c8 = local_11c8 & 0xffffff00;
              local_11d0 = (float *)&local_a18;
              local_11d8 = (float *)((ulonglong)local_11d8._4_4_ << 0x20);
              FUN_1400da838(uVar18,lVar17);
              return;
            }
            goto LAB_1402b36a1;
          }
          if (DAT_14050be90 < 110.336) {
            DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
          }
          iVar11 = *(int *)(*(longlong *)(param_6 + 10) + 0x7c);
          DAT_14050be8c = DAT_14050be8c + 1;
          lVar19 = FUN_1401b4b80();
          fVar36 = *(float *)(lVar19 + 0x20) * 16.0 + *param_4;
          lVar19 = FUN_1401b4b80();
          fVar31 = *(float *)(lVar19 + 0x24) * 16.0 + param_4[1];
          lVar19 = FUN_1400a2050();
          local_1168 = *(uint *)(lVar19 + 0x2ec) / 200;
          if (iVar11 != 0) {
            uVar18 = FUN_1400a2050();
            uVar12 = FUN_1400077e8(uVar18);
            iVar15 = FUN_140008a88(uVar12);
            FUN_140091658((iVar11 * 10) % 600 + 1000,iVar11 * 10 + iVar15);
            fVar44 = (float)FUN_1400904ec();
            local_1150 = CONCAT44(local_1150._4_4_,0x41000000);
            iVar15 = FUN_1402d3d58();
            if (iVar15 % 100 == 0x59) {
              DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
            }
            fVar44 = fVar44 * 3.0 + 8.0;
            local_1150 = CONCAT44(fVar44,(undefined4)local_1150);
            if (piVar35[1] == 0x7d) {
              pfVar21 = (float *)FUN_14028f920(param_6,local_468);
              lVar19 = local_1170;
              local_10fc = pfVar21[1] - 9.0;
              local_1100 = *pfVar21 - 8.0;
              local_108 = CONCAT44(local_10fc,local_1100);
              local_1150 = CONCAT44(fVar44 * 0.5,0x40800000);
              local_1108 = WorldObject::vftable;
              puVar22 = (undefined2 *)0x0;
              local_10f4 = 0;
              local_10ec = 0;
              sVar7 = (short)iVar11 + *(short *)(*(longlong *)(param_6 + 10) + 0xc);
              DAT_14050be90 = DAT_14050be90 + 0.0;
              local_10f8._0_3_ = CONCAT12(1,sVar7);
              local_10f8 = (uint)(uint3)local_10f8;
              DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
              local_11a0 = 0;
              local_11a8 = 0;
              local_11b0 = (float *)((ulonglong)local_11b0 & 0xffffffffffffff00);
              local_11b8 = &local_1108;
              local_11c0 = 0.0;
              local_11c8 = local_11c8 & 0xffffff00;
              local_11d0._0_4_ = 0x3f000000;
              local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
              FUN_1402b8488(local_1170,sVar7,&local_108,&local_1150);
              pfVar21 = (float *)FUN_14028f920(param_6,local_460);
              local_10fc = pfVar21[1] - 4.5;
              local_1100 = *pfVar21 - 0.0;
              local_108 = CONCAT44(local_10fc,local_1100);
              cVar5 = *(char *)(*(longlong *)(param_6 + 10) + 8);
              if ((cVar5 == '>') || (cVar5 == 'G')) {
                puVar22 = *(undefined2 **)(*(longlong *)(param_6 + 10) + 0xd0);
              }
              local_10f8._0_3_ = CONCAT12(1,*puVar22);
              local_11a0 = 0;
              local_11a8 = 0;
              local_11b0 = (float *)((ulonglong)local_11b0 & 0xffffffffffffff00);
              local_11b8 = &local_1108;
              local_11c0 = 0.0;
              local_11c8 = local_11c8 & 0xffffff00;
              local_11d0 = (float *)CONCAT44(local_11d0._4_4_,0x3f000000);
              local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
              FUN_1402b8488(lVar19,*puVar22,&local_108,&local_1150);
              FUN_14029e150(&local_1108);
            }
            else {
              DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
              pfVar21 = (float *)FUN_14028f920(param_6,local_470);
              local_1074 = pfVar21[1] - 9.0;
              local_1078 = *pfVar21 - 8.0;
              local_1128 = CONCAT44(local_1074,local_1078);
              DAT_14050be90 = DAT_14050be90 + -578.166;
              local_1080 = WorldObject::vftable;
              local_106c = 0;
              local_106e = 1;
              local_1064 = 0;
              if (DAT_14050be90 < 174.559) {
                DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
              }
              local_11a0 = 0;
              local_11a8 = 0;
              local_11b0 = (float *)((ulonglong)local_11b0 & 0xffffffffffffff00);
              local_11b8 = &local_1080;
              local_11c0 = 0.0;
              local_11c8 = local_11c8 & 0xffffff00;
              local_11d0 = (float *)CONCAT44(local_11d0._4_4_,0x3f800000);
              local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
              local_1070 = (short)iVar11;
              FUN_1402b8488(local_1170,iVar11,&local_1128,&local_1150);
              FUN_14029e150(&local_1080);
            }
          }
          local_b18 = fVar36;
          local_b14 = fVar31;
          lVar19 = FUN_1401b4b80();
          local_b08 = *(undefined4 *)(lVar19 + 0x20);
          local_b04 = *(undefined4 *)(lVar19 + 0x24);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          uVar30 = (undefined1)local_1188;
          local_11b0 = &local_b18;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c8 = 1;
          local_11d0 = (float *)&local_b08;
          local_11c0 = (float)uVar13;
          local_11a8 = uVar30;
          local_11d8._0_4_ = (uint)*(byte *)((longlong)piVar35 + 0x61);
          FUN_1400826b4();
          if (iVar11 != 0) {
            DAT_14050be8c = DAT_14050be8c + 1;
            local_af8 = fVar36;
            local_af4 = fVar31;
            lVar19 = FUN_1401b4b80();
            local_ae8 = *(undefined4 *)(lVar19 + 0x20);
            local_ae4 = *(undefined4 *)(lVar19 + 0x24);
            local_1190 = 0;
            local_1198 = &DAT_140409480;
            local_11a0 = 0;
            local_11b0 = &local_af8;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11c8 = 1;
            local_11d0 = (float *)&local_ae8;
            local_11d8._0_4_ = (uint)*(byte *)((longlong)piVar35 + 0x61);
            local_11c0 = (float)uVar13;
            local_11a8 = uVar30;
            FUN_1400826b4();
            if (DAT_14050be90 < 89.7717) {
              DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
            }
          }
          piVar25 = (int *)0x0;
          if (piVar35[1] == 0x7d) {
            lVar19 = *(longlong *)(param_6 + 10);
            if ((*(char *)(lVar19 + 8) == '>') || (*(char *)(lVar19 + 8) == 'G')) {
              piVar25 = *(int **)(lVar19 + 0xd0);
            }
            if (((0 < *(int *)(lVar19 + 0x120)) && (*(int *)(lVar19 + 300) != 0)) && (*piVar25 != 0)
               ) {
              local_ad8 = fVar36;
              local_ad4 = fVar31;
              lVar19 = FUN_1401b4b80();
              local_ac8 = *(undefined4 *)(lVar19 + 0x20);
              local_ac4 = *(undefined4 *)(lVar19 + 0x24);
              local_1190 = 0;
              local_1198 = &DAT_140409480;
              local_11a0 = 0;
              local_11b0 = &local_ad8;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11c8 = 1;
              local_11d0 = (float *)&local_ac8;
              local_11d8._0_4_ = (uint)*(byte *)((longlong)piVar35 + 0x61);
              local_11c0 = (float)uVar13;
              local_11a8 = uVar30;
              FUN_1400826b4(lVar17);
              DAT_14050be90 = DAT_14050be90 + 1.0;
            }
            uVar9 = FUN_140292ca0(param_6);
            iVar11 = FUN_14027db34(uVar9);
            if (piVar25[1] < iVar11 + -0x19) {
LAB_1402b3242:
              if (piVar25[1] != 0) goto LAB_1402b3316;
            }
            else if (piVar25[1] != 0) {
              if ((local_1168 & 1) == 0) {
                local_ab8 = fVar36;
                local_ab4 = fVar31;
                lVar19 = FUN_1401b4b80();
                local_aa8 = *(undefined4 *)(lVar19 + 0x20);
                local_aa4 = *(undefined4 *)(lVar19 + 0x24);
                local_1190 = 0;
                local_1198 = &DAT_140409480;
                local_11a0 = 0;
                local_11b0 = &local_ab8;
                local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
                local_11c8 = 1;
                local_11d0 = (float *)&local_aa8;
                local_11d8._0_4_ = (uint)*(byte *)((longlong)piVar35 + 0x61);
                local_11c0 = (float)uVar13;
                local_11a8 = uVar30;
                FUN_1400826b4(lVar17);
              }
              goto LAB_1402b3242;
            }
            if ((*piVar25 != 0) && ((local_1168 & 1) == 0)) {
              local_a98 = fVar36;
              local_a94 = fVar31;
              lVar19 = FUN_1401b4b80();
              local_a88 = *(undefined4 *)(lVar19 + 0x20);
              local_a84 = *(undefined4 *)(lVar19 + 0x24);
              local_1190 = 0;
              local_1198 = &DAT_140409480;
              local_11a0 = 0;
              local_11b0 = &local_a98;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11c8 = 1;
              local_11d0 = (float *)&local_a88;
              local_11d8._0_4_ = (uint)*(byte *)((longlong)piVar35 + 0x61);
              local_11c0 = (float)uVar13;
              local_11a8 = uVar30;
              FUN_1400826b4(lVar17);
              DAT_14050be90 = DAT_14050be90 + -8127.96;
            }
          }
LAB_1402b3316:
          if ((piVar35[1] == 0x7d) && (*(int *)(*(longlong *)(param_6 + 10) + 0x120) == 0)) {
            local_a78 = fVar36;
            local_a74 = fVar31;
            lVar19 = FUN_1401b4b80();
            local_a68 = *(float *)(lVar19 + 0x20);
            local_a64 = *(undefined4 *)(lVar19 + 0x24);
            local_11b0 = &local_a78;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11d0 = &local_a68;
            local_11a8 = uVar30;
          }
          else {
            if (*(int *)(*(longlong *)(param_6 + 10) + 0x120) != 0) {
              return;
            }
            local_a58 = fVar36;
            local_a54 = fVar31;
            lVar19 = FUN_1401b4b80();
            local_a48 = *(float *)(lVar19 + 0x20);
            local_a44 = *(undefined4 *)(lVar19 + 0x24);
            local_11b0 = &local_a58;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11d0 = &local_a48;
            local_11a8 = uVar30;
          }
        }
        local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(uint)*(byte *)((longlong)piVar35 + 0x61));
        local_11c0 = (float)uVar13;
        goto LAB_1402b126a;
      }
LAB_1402b36a1:
      if (piVar35[1] == 0x34) {
        if (param_6 != (int *)0x0) {
          if ((*(longlong *)(param_6 + 10) != 0) && (param_5 == 0.0)) {
            bVar6 = *(byte *)(*(longlong *)(param_6 + 10) + 0x78);
            sVar7 = FUN_140292ca0(param_6);
            if ((((sVar7 != 0x176e) && (sVar7 = FUN_140292ca0(param_6), sVar7 != 0x1768)) &&
                ((sVar7 = FUN_140292ca0(param_6), sVar7 != 0x176c &&
                 ((sVar7 = FUN_140292ca0(param_6), sVar7 != 0x176a &&
                  (sVar7 = FUN_140292ca0(param_6), sVar7 != 6000)))))) && (bVar6 < 5)) {
              if (DAT_14050be90 < 86.1278) {
                DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
              }
              uVar13 = FUN_140270fc4(CONCAT71(0x17,bVar6));
            }
            if ((*(int *)(lVar17 + 0x20) == 2000000000) && (*(longlong *)(lVar17 + 0x60) == 0)) {
              FUN_1400999a8("ERROR: Surface for item %d not loaded!",local_1184);
LAB_1402b17f4:
              DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
              return;
            }
            local_a08 = 0;
            local_a04 = 0;
            lVar19 = FUN_1401b4b80();
            local_9f8 = *(undefined4 *)(lVar19 + 0x20);
            local_9f4 = *(undefined4 *)(lVar19 + 0x24);
            uVar33 = (longlong)(int)param_3 / (longlong)*(int *)(lVar17 + 0x80);
            uVar1 = (longlong)(int)param_3 % (longlong)*(int *)(lVar17 + 0x80);
            local_1190 = 0;
            local_1198 = &DAT_140409480;
            local_11a0 = 0;
            local_11a8 = (byte)local_1188;
            local_11b0 = (float *)&local_a08;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11c8 = 0;
            local_11d0 = (float *)&local_9f8;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)uVar33);
            local_11c0 = (float)uVar13;
            FUN_1400826b4(lVar17,uVar1 & 0xffffffff,uVar33 & 0xffffffff,uVar1 & 0xffffffff);
            sVar7 = FUN_140292ca0(param_6);
            if ((sVar7 == 0x650) || (sVar7 = FUN_140292ca0(param_6), sVar7 == 0x67a)) {
              local_1160 = local_3c8;
              uVar18 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                       basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                 (local_3c8,"interface/flags/game_icons.rttex");
              uVar29 = FUN_1400a6e18();
              uVar18 = FUN_1400a5b5c(uVar29,local_208,uVar18);
              uVar29 = FUN_140008a6c();
              lVar17 = FUN_14006970c(uVar29,uVar18,0);
              std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
              ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_208);
              if (lVar17 == 0) {
                pcVar26 = "Error loading team icons";
                goto LAB_1402b3a2f;
              }
              FUN_1400824f4(lVar17,0x10,0x10);
              FUN_140080d10(lVar17,0);
              FUN_1401b4b80();
              FUN_1401b4b80();
              if (DAT_14050be90 < 164.879) {
                DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
              }
              lVar19 = FUN_1401b4b80();
              fVar36 = *(float *)(lVar19 + 0x20);
              fVar44 = (float)FUN_14009045c(1000);
              lVar19 = FUN_1401b4b80();
              fVar31 = *(float *)(lVar19 + 0x24);
              fVar45 = (float)FUN_14009045c(800);
              local_9b4 = (fVar45 * 0.1 + 1.0) * fVar31;
              DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
              local_9c8[0] = 0.0;
              local_9c8[1] = 0.0;
              local_9b8 = (fVar44 * 0.1 + 1.0) * fVar36;
              iVar11 = FUN_14008c444(0x40);
              local_11c0 = (float)(iVar11 - 0x100);
              local_1198 = (undefined *)0x0;
              local_11a8 = 0;
              local_11b0 = local_9c8;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11c8 = 1;
              local_11d0 = &local_9b8;
              local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffff00000000);
            }
            else {
              sVar7 = FUN_140292ca0(param_6);
              if ((sVar7 != 0x652) && (sVar7 = FUN_140292ca0(param_6), sVar7 != 0x678)) {
                return;
              }
              local_1160 = local_3e8;
              uVar18 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                       basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                 (local_3e8,"interface/flags/game_icons.rttex");
              uVar29 = FUN_1400a6e18();
              uVar18 = FUN_1400a5b5c(uVar29,local_228,uVar18);
              uVar29 = FUN_140008a6c();
              lVar17 = FUN_14006970c(uVar29,uVar18,0);
              std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
              ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_228);
              DAT_14050be8c = DAT_14050be8c + 1;
              if (lVar17 == 0) {
                pcVar26 = "Error loading team icons";
LAB_1402b3a2f:
                FUN_1400999a8(pcVar26);
                return;
              }
              FUN_1400824f4(lVar17,0x10,0x10);
              FUN_140080d10(lVar17,0);
              DAT_14050be90 = DAT_14050be90 + 4.0;
              FUN_1401b4b80();
              FUN_1401b4b80();
              local_9e8[0] = 0.0;
              local_9e8[1] = 0.0;
              lVar19 = FUN_1401b4b80();
              local_9d8 = *(float *)(lVar19 + 0x20);
              local_9d4 = *(undefined4 *)(lVar19 + 0x24);
              local_1198 = (undefined *)0x0;
              local_11a8 = 0;
              local_11b0 = local_9e8;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11c0 = -NAN;
              local_11c8 = 1;
              local_11d0 = &local_9d8;
              local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffff00000000);
            }
            goto LAB_1402b07eb;
          }
          goto LAB_1402b3b89;
        }
      }
      else {
LAB_1402b3b89:
        if ((param_6 != (int *)0x0) && (piVar35[0x16] == 0x2b)) {
          FUN_1401b4b80();
          FUN_1401b4b80();
          DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
          lVar19 = FUN_1401b4b80();
          fVar36 = *(float *)(lVar19 + 0x20);
          uVar18 = FUN_1400a2050();
          uVar12 = FUN_1400077e8(uVar18);
          iVar11 = FUN_140008a88(uVar12);
          fVar44 = (float)FUN_140091658(1000,(uint)*(byte *)((longlong)param_6 + 0xb) * 0x173 +
                                             (uint)*(byte *)((longlong)param_6 + 10) * 0x241 +
                                             iVar11);
          lVar19 = FUN_1401b4b80();
          fVar31 = *(float *)(lVar19 + 0x24);
          uVar18 = FUN_1400a2050();
          uVar12 = FUN_1400077e8(uVar18);
          iVar11 = FUN_140008a88(uVar12);
          fVar45 = (float)FUN_140091658(800,(uint)*(byte *)((longlong)param_6 + 0xb) * 0x173 +
                                            (uint)*(byte *)((longlong)param_6 + 10) * 0x241 + iVar11
                                       );
          local_994 = (fVar45 * 0.2 + 0.9) * fVar31;
          local_9a8[0] = 0.0;
          local_9a8[1] = 0.0;
          local_1198 = (undefined *)0x0;
          local_11a8 = 0;
          local_11b0 = local_9a8;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11d0 = &local_998;
          local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)param_3 / *(int *)(lVar17 + 0x80));
          local_11c0 = (float)uVar13;
          local_998 = (fVar44 * 0.2 + 0.9) * fVar36;
          goto LAB_1402b0958;
        }
      }
      lVar19 = local_1170;
      if ((((*piVar35 == 0xc80) && (iVar11 = FUN_14029b208(), iVar11 != 0xb)) &&
          (iVar11 = FUN_14029b208(), iVar11 != 0xc)) &&
         ((iVar11 = FUN_14029b208(), iVar11 != 0xd && (iVar11 = FUN_14029b208(), iVar11 != 0x14))))
      {
        param_3 = (float)((int)param_3 + 1);
        local_1180 = param_3;
      }
      fVar36 = DAT_14050be90;
      if (((param_7 != '\0') && (*(char *)(lVar19 + 0x23a8) == '\0')) && (piVar35[1] == 0x1c)) {
        fVar36 = DAT_14050be90 + 114654.0;
        DAT_14050be90 = fVar36;
        cVar5 = FUN_1402bfc3c();
        if (cVar5 == '\0') {
          if (*(int *)(lVar19 + 0x1960) == 0) {
            DAT_14050be90 = fVar36 + 132293.0;
            return;
          }
          uVar13 = 0xffffff60;
          local_1150 = 0xffffff60;
        }
      }
      if (((lVar17 == 0) ||
          (((*(int *)(lVar17 + 0x20) == 2000000000 && (*(longlong *)(lVar17 + 0x60) == 0)) ||
           (*(int *)(lVar17 + 0x80) == 0)))) || (*(int *)(lVar17 + 0x84) == 0)) {
        FUN_1400999a8("ERROR: Surface for item %d not loaded (2)!",local_1184);
        fVar36 = 33.534;
        goto LAB_1402b8085;
      }
      if (((param_5 == 0.0) && (param_6 != (int *)0x0)) && (piVar35[0x16] == 0x19)) {
        if (fVar36 < 46.5367) {
          DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
        }
        for (fVar36 = (float)((uint)*(byte *)((longlong)param_6 + 10) +
                             (uint)*(byte *)((longlong)param_6 + 10) * 4) +
                      *(float *)(lVar19 + 0x1968) +
                      (float)((uint)*(byte *)((longlong)param_6 + 0xb) << 3); 360.0 <= fVar36;
            fVar36 = fVar36 + -360.0) {
        }
        local_11d0 = &local_117c;
        local_11d8 = &local_1154;
        FUN_1402c1094();
        uVar13 = (((int)local_117c * 0x100 + (int)local_1154) * 0x100 + (int)local_1158) * 0x100 +
                 0xff;
        local_1150 = (ulonglong)uVar13;
      }
      if (piVar35[0x16] == 0x1d) {
LAB_1402b5798:
        uVar14 = piVar35[0x43];
        uVar18 = FUN_1400a2050();
        uVar12 = FUN_1400077e8(uVar18);
        uVar33 = FUN_140008a88(uVar12);
        uVar28 = local_1188;
        fVar36 = ((float)((uVar33 & 0xffffffff) % (ulonglong)uVar14) * 360.0) / (float)(int)uVar14;
        bVar6 = (byte)local_1188;
        if ((bVar6 != 0) || ((piVar35[0x16] == 0x25 && ((*(byte *)(param_6 + 2) >> 5 & 1) != 0)))) {
          fVar36 = 360.0 - fVar36;
          DAT_14050be90 = DAT_14050be90 + 45095.3;
        }
        lVar19 = FUN_1401b4b80();
        fVar31 = *(float *)(lVar19 + 0x20);
        fVar44 = *param_4;
        DAT_14050be8c = DAT_14050be8c + 1;
        lVar19 = FUN_1401b4b80();
        local_784 = *(float *)(lVar19 + 0x24) * 16.0 + param_4[1];
        DAT_14050be90 = DAT_14050be90 + 251113.0;
        local_788 = fVar31 * 16.0 + fVar44;
        lVar19 = FUN_1401b4b80();
        local_778 = *(float *)(lVar19 + 0x20);
        local_774 = *(undefined4 *)(lVar19 + 0x24);
        iVar11 = *(int *)(lVar17 + 0x80);
        local_11b0 = &local_788;
        local_11b8 = (undefined ***)CONCAT44(local_11b8._4_4_,fVar36);
        local_11d0 = &local_778;
        local_11a8 = bVar6;
LAB_1402b58ea:
        local_1190 = 0;
        local_1198 = &DAT_140409480;
        local_11a0 = 0;
        local_11c8 = 1;
        local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)param_3 / iVar11);
        local_11c0 = (float)uVar13;
        FUN_1400826b4();
        fVar36 = local_1180;
      }
      else if (piVar35[0x16] == 0x25) {
        if (param_6 != (int *)0x0) {
          iVar11 = FUN_140253ba8(param_6);
          if (0 < iVar11) goto LAB_1402b5798;
          goto LAB_1402b3f11;
        }
LAB_1402b4059:
        if (((param_8 != '\0') && (param_6 != (int *)0x0)) &&
           ((sVar7 = FUN_140292ca0(param_6), sVar7 == 0xcc2 ||
            (sVar7 = FUN_140292ca0(param_6), sVar7 == 0xcc4)))) {
          lVar19 = FUN_1401b4b80();
          fVar36 = *(float *)(lVar19 + 0x20);
          fVar31 = *(float *)(lVar19 + 0x24);
          lVar19 = FUN_1401b4b80();
          fVar44 = *(float *)(lVar19 + 0x20);
          fVar45 = *param_4;
          lVar19 = FUN_1401b4b80();
          fVar43 = *(float *)(lVar19 + 0x24);
          fVar38 = param_4[1];
          uVar18 = FUN_1400a2050();
          uVar12 = FUN_1400077e8(uVar18);
          iVar11 = FUN_140008a88(uVar12);
          fVar37 = (float)FUN_140091658(2000,iVar11 + ((uint)*(byte *)((longlong)param_6 + 0xb) +
                                                      (uint)*(byte *)((longlong)param_6 + 10)) * 100
                                       );
          fVar37 = fVar37 * 0.6;
          DAT_14050be90 = DAT_14050be90 + 93831.7;
          if (fVar37 < 0.0) {
            fVar37 = fVar37 * 0.15;
          }
          sVar7 = FUN_140292ca0(param_6);
          if (sVar7 == 0xcc2) {
            fVar36 = fVar36 * (1.0 - fVar37);
          }
          else {
            fVar31 = fVar31 * (1.0 - fVar37);
            DAT_14050be8c = DAT_14050be8c + 0xb;
          }
          iVar11 = *(int *)(lVar17 + 0x80);
          local_11b0 = &local_968;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11d0 = &local_958;
          uVar28 = local_1188;
          local_11a8 = (byte)local_1188;
          local_968 = fVar44 * 16.0 + fVar45;
          local_964 = fVar43 * 16.0 + fVar38;
          local_958 = fVar36;
          local_954 = fVar31;
          goto LAB_1402b58ea;
        }
        if (((param_7 == '\0') && (param_6 != (int *)0x0)) &&
           (sVar7 = FUN_140292ca0(param_6), sVar7 == 0xcc6)) {
          uVar18 = FUN_1400a2050();
          uVar12 = FUN_1400077e8(uVar18);
          uVar14 = FUN_140008a88(uVar12);
          if (uVar14 < (uint)param_6[0xf]) {
            fVar36 = param_4[1];
            lVar19 = FUN_1401b4b80();
            fVar31 = *(float *)(lVar19 + 0x20);
            fVar44 = *(float *)(lVar19 + 0x24);
            lVar19 = FUN_1401b4b80();
            fVar45 = *(float *)(lVar19 + 0x20);
            fVar43 = *param_4;
            lVar19 = FUN_1401b4b80();
            fVar38 = *(float *)(lVar19 + 0x24);
            uVar8 = *(ushort *)(param_6 + 1);
            lVar19 = FUN_1400a20d8();
            iVar11 = *(int *)((ulonglong)uVar8 * 0x378 + *(longlong *)(lVar19 + 8) + 0x10c);
            iVar15 = FUN_140253ba8(param_6);
            uVar28 = local_1188;
            fVar37 = (float)iVar15 / (float)iVar11;
            if (fVar37 <= 0.9) {
              DAT_14050be8c = DAT_14050be8c + 0x44;
            }
            else {
              fVar37 = (1.0 - fVar37) * 10.0;
            }
            local_934 = fVar44 * (1.0 - fVar37);
            local_1190 = 0;
            local_1198 = &DAT_140409480;
            local_11a0 = 0;
            local_11a8 = (byte)local_1188;
            local_11b0 = &local_948;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11c8 = 2;
            local_11d0 = &local_938;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)param_3 / *(int *)(lVar17 + 0x80));
            local_11c0 = (float)uVar13;
            local_948 = fVar45 * 16.0 + fVar43;
            local_944 = fVar36 + fVar38 * 32.0;
            local_938 = fVar31;
            FUN_1400826b4(lVar17);
            DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
            fVar36 = local_1180;
            goto LAB_1402b5911;
          }
        }
        if (param_8 == '\0') {
          if (param_7 == '\0') {
            if (param_6 == (int *)0x0) goto LAB_1402b49d3;
            sVar7 = FUN_140292ca0(param_6);
            if (sVar7 == 0xebc) {
              iVar15 = FUN_140253ba8();
              iVar11 = DAT_14050be8c;
              DAT_14050be8c = DAT_14050be8c + 1;
              uVar28 = local_1188;
              fVar36 = local_1180;
              if ((*(byte *)(param_6 + 2) >> 6 & 1) == 0) {
                if (iVar15 < 1) goto LAB_1402b5911;
                fVar31 = (float)iVar15 / 500.0;
              }
              else if (iVar15 < 1) {
                fVar31 = 1.0;
                DAT_14050be8c = iVar11 + 2;
              }
              else {
                fVar31 = (500.0 - (float)iVar15) / 500.0;
                DAT_14050be8c = iVar11 + 3;
              }
              if (0.0 < fVar31) {
                fVar36 = param_4[1];
                lVar19 = FUN_1401b4b80();
                fVar44 = *(float *)(lVar19 + 0x20);
                fVar45 = *param_4;
                lVar19 = FUN_1401b4b80();
                fVar43 = *(float *)(lVar19 + 0x24);
                lVar19 = FUN_1401b4b80();
                fVar38 = *(float *)(lVar19 + 0x24);
                local_928 = fVar44 * 16.0 + fVar45;
                local_924 = fVar36 + fVar43 * 32.0;
                lVar19 = FUN_1401b4b80();
                local_918 = *(float *)(lVar19 + 0x20);
                local_1190 = 0;
                local_1198 = &DAT_140409480;
                local_11a0 = 0;
                local_11a8 = 0;
                local_11b0 = &local_928;
                local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
                local_11c8 = 2;
                local_11d0 = &local_918;
                local_11d8 = (float *)CONCAT44(local_11d8._4_4_,
                                               (int)param_3 / *(int *)(lVar17 + 0x80));
                local_11c0 = (float)uVar13;
                local_914 = fVar31 * fVar38;
                FUN_1400826b4();
                DAT_14050be8c = DAT_14050be8c + 1;
                uVar28 = local_1188;
                fVar36 = local_1180;
              }
              goto LAB_1402b5911;
            }
            sVar7 = FUN_140292ca0(param_6);
            if (sVar7 == 0xda8) {
              uVar18 = FUN_1400a2050();
              uVar12 = FUN_1400077e8(uVar18);
              uVar14 = FUN_140008a88(uVar12);
              if ((uint)param_6[0xf] <= uVar14) goto LAB_1402b471e;
              fVar36 = param_4[1];
              lVar19 = FUN_1401b4b80();
              fVar31 = *(float *)(lVar19 + 0x20);
              uVar12 = *(undefined4 *)(lVar19 + 0x24);
              lVar19 = FUN_1401b4b80();
              fVar44 = *(float *)(lVar19 + 0x20);
              fVar45 = *param_4;
              lVar19 = FUN_1401b4b80();
              fVar43 = *(float *)(lVar19 + 0x24);
              uVar8 = *(ushort *)(param_6 + 1);
              lVar19 = FUN_1400a20d8();
              iVar11 = *(int *)((ulonglong)uVar8 * 0x378 + *(longlong *)(lVar19 + 8) + 0x10c);
              iVar15 = FUN_140253ba8(param_6);
              for (fVar38 = ((float)iVar15 / (float)iVar11) * 8.0; 2.0 < fVar38;
                  fVar38 = fVar38 + -2.0) {
              }
              local_11a8 = (byte)local_1188;
              DAT_14050be8c =
                   DAT_14050be8c + ((0x1b - DAT_14050be88) - (int)(DAT_14050be90 + 153668.0));
              fVar37 = 1.5;
              if ((0.5 < fVar38) && (fVar38 <= 1.5)) {
                local_11a8 = local_11a8 == 0;
              }
              if (fVar38 <= 1.5) {
                if (fVar38 <= 1.0) {
                  if (0.5 < fVar38) {
                    fVar38 = fVar38 - 0.5;
                    goto LAB_1402b466c;
                  }
                  fVar37 = 0.5;
                }
                fVar38 = fVar37 - fVar38;
                DAT_14050be8c = DAT_14050be8c + 1;
              }
              else {
                fVar38 = fVar38 - 1.5;
              }
LAB_1402b466c:
              fVar37 = 1.0;
              if (fVar38 * 2.1 <= 1.0) {
                fVar37 = fVar38 * 2.1;
              }
              local_8f8 = 0.1;
              if (0.1 <= fVar37) {
                local_8f8 = fVar37;
              }
              local_8f8 = fVar31 * local_8f8;
              DAT_14050be90 = DAT_14050be90 + 153668.0 + 1.0;
              iVar11 = *(int *)(lVar17 + 0x80);
              local_11b0 = &local_908;
              local_11d0 = &local_8f8;
              local_908 = fVar44 * 16.0 + fVar45;
              local_904 = fVar36 + fVar43 * 32.0;
              local_8f4 = uVar12;
            }
            else {
LAB_1402b471e:
              sVar7 = FUN_140292ca0(param_6);
              if (sVar7 != 0xdaa) goto LAB_1402b49d3;
              if ((*(byte *)(param_6 + 2) >> 6 & 1) == 0) {
                uVar18 = FUN_1400a2050();
                uVar12 = FUN_1400077e8(uVar18);
                uVar14 = FUN_140008a88(uVar12);
                if ((uint)param_6[0xf] <= uVar14) goto LAB_1402b49d3;
              }
              fVar36 = param_4[1];
              DAT_14050be8c = DAT_14050be8c + 2;
              lVar19 = FUN_1401b4b80();
              fVar31 = *(float *)(lVar19 + 0x20);
              fVar44 = *(float *)(lVar19 + 0x24);
              lVar19 = FUN_1401b4b80();
              fVar45 = *(float *)(lVar19 + 0x20);
              fVar43 = *param_4;
              lVar19 = FUN_1401b4b80();
              fVar38 = *(float *)(lVar19 + 0x24);
              uVar8 = *(ushort *)(param_6 + 1);
              lVar19 = FUN_1400a20d8();
              iVar11 = *(int *)((ulonglong)uVar8 * 0x378 + *(longlong *)(lVar19 + 8) + 0x10c);
              iVar15 = FUN_140253ba8(param_6);
              local_8d4 = fVar44 * (((float)iVar15 / (float)iVar11) * 0.5 + 0.5);
              iVar11 = *(int *)(lVar17 + 0x80);
              local_11a8 = (byte)local_1188;
              local_11b0 = &local_8e8;
              local_11d0 = &local_8d8;
              local_8e8 = fVar45 * 16.0 + fVar43;
              local_8e4 = fVar36 + fVar38 * 32.0;
              local_8d8 = fVar31;
            }
            uVar28 = local_1188;
            local_1190 = 0;
            local_1198 = &DAT_140409480;
            local_11a0 = 0;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11c8 = 2;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)param_3 / iVar11);
            local_11c0 = (float)uVar13;
            FUN_1400826b4();
            fVar36 = local_1180;
            goto LAB_1402b5911;
          }
LAB_1402b48b6:
          if ((param_6 != (int *)0x0) && (*(short *)((longlong)param_6 + 6) == 0x1498)) {
            lVar19 = FUN_1401b4b80();
            fVar36 = *(float *)(lVar19 + 0x20);
            fVar31 = *param_4;
            lVar19 = FUN_1401b4b80();
            fVar44 = *(float *)(lVar19 + 0x24);
            fVar45 = param_4[1];
            uVar18 = FUN_1400a2050();
            uVar12 = FUN_1400077e8(uVar18);
            FUN_140008a88(uVar12);
            DAT_14050be8c = DAT_14050be8c + 0x1e;
            local_8c8 = fVar36 * 16.0 + fVar31;
            local_8c4 = fVar44 * 16.0 + fVar45;
            lVar19 = FUN_1401b4b80();
            local_8b8 = *(undefined4 *)(lVar19 + 0x20);
            local_8b4 = *(undefined4 *)(lVar19 + 0x24);
            local_1190 = 0;
            local_1198 = &DAT_140409480;
            local_11a0 = 0;
            local_11a8 = (byte)local_1188;
            local_11b0 = &local_8c8;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11c8 = 1;
            local_11d0 = (float *)&local_8b8;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,
                                           (uint)*(byte *)((longlong)piVar35 + 0x61));
            local_11c0 = (float)uVar13;
            FUN_1400826b4(lVar17);
            fVar36 = 190.55;
LAB_1402b8085:
            if (fVar36 <= DAT_14050be90) {
              return;
            }
            DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
            return;
          }
        }
        else if (param_7 != '\0') goto LAB_1402b48b6;
LAB_1402b49d3:
        fVar31 = *param_4;
        fVar44 = param_4[1];
        if (param_7 == '\0') {
          uVar18 = FUN_1400a6e70();
          lVar19 = FUN_1401a9618(uVar18);
          if (lVar19 != 0) {
            uVar18 = FUN_1400a6e70();
            uVar18 = FUN_1401a9618(uVar18);
            cVar5 = FUN_14024719c(uVar18,param_6);
            if ((cVar5 != '\0') && (param_5 == 0.0)) {
              iVar11 = FUN_1402d3d58();
              if (iVar11 % 100 == 0x43) {
                DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
              }
              iVar11 = FUN_14008c444(0xffffffff,1);
              fVar31 = fVar31 + (float)iVar11;
              iVar11 = FUN_14008c444(0xffffffff,1);
              fVar44 = fVar44 + (float)iVar11;
              iVar11 = FUN_14008c444(0,0x100);
              iVar15 = FUN_14008c444(0,0x100);
              iVar16 = FUN_14008c444(0,0x100);
              uVar13 = ((iVar11 * 0x100 + iVar15) * 0x100 + iVar16) * 0x100 + 0xff;
              local_1150 = (ulonglong)uVar13;
              iVar11 = FUN_1402d3d58();
              if (iVar11 % 100 == 0x24) {
                DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
              }
            }
          }
        }
        if ((param_8 == '\0') || (param_6 == (int *)0x0)) {
LAB_1402b4e43:
          lVar19 = local_1170;
          fVar36 = local_1180;
          if ((((param_7 == '\0') &&
               (sVar7 = FUN_140292ca0(param_6), lVar19 = local_1170, fVar36 = local_1180,
               sVar7 == 0x1ce2)) && (*(longlong *)(param_6 + 10) != 0)) &&
             (*(int *)(*(longlong *)(param_6 + 10) + 0x7c) == 2)) {
            iVar11 = FUN_14008c444(0xfffffffd,3);
            fVar31 = fVar31 + (float)iVar11;
            iVar11 = FUN_14008c444(0xffffffff,1);
            fVar44 = fVar44 + (float)iVar11;
            iVar11 = FUN_14008c41c(10);
            lVar19 = local_1170;
            fVar36 = local_1180;
            if (iVar11 < 3) {
              uVar18 = FUN_14028f920(param_6,local_450);
              lVar19 = local_1170;
              local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
              FUN_14019c228(local_1170 + 200,0x98,uVar18);
              fVar36 = local_1180;
            }
          }
        }
        else {
          sVar7 = FUN_140292ca0(param_6);
          if (sVar7 == 0xcbe) {
            lVar19 = FUN_1401b4b80();
            fVar36 = *(float *)(lVar19 + 0x20);
            uVar18 = FUN_1400a2050();
            uVar12 = FUN_1400077e8(uVar18);
            iVar11 = FUN_140008a88(uVar12);
            fVar45 = (float)FUN_140091658(2000,((uint)*(byte *)((longlong)param_6 + 0xb) +
                                               (uint)*(byte *)((longlong)param_6 + 10)) * 100 +
                                               iVar11);
            fVar36 = fVar45 * 10.0 * fVar36;
            if (fVar36 < 0.0) {
              fVar36 = fVar36 / 10.0;
              DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
            }
            bVar6 = (byte)local_1188;
            if (bVar6 == 0) {
              fVar31 = fVar31 + fVar36;
            }
            else {
              fVar31 = fVar31 - fVar36;
              DAT_14050be8c = DAT_14050be8c + 1;
            }
          }
          else {
            bVar6 = (byte)local_1188;
          }
          sVar7 = FUN_140292ca0(param_6);
          if (sVar7 == 0xde6) {
            DAT_14050be8c = DAT_14050be8c + 1;
            lVar19 = FUN_1401b4b80();
            fVar36 = *(float *)(lVar19 + 0x20) * 3.0;
            if (bVar6 == 0) {
              fVar31 = fVar31 - fVar36;
              DAT_14050be90 = DAT_14050be90 + 135234.0;
            }
            else {
              fVar31 = fVar31 + fVar36;
            }
            lVar19 = FUN_1401b4b80();
            fVar45 = *(float *)(lVar19 + 0x24);
            fVar43 = 0.0;
            if ((*(longlong *)(param_6 + 10) != 0) && (uVar14 = FUN_1402970b0(), 499 < uVar14)) {
              lVar19 = FUN_1401b4b80();
              fVar43 = *(float *)(lVar19 + 0x24);
              uVar18 = FUN_1400a2050();
              uVar12 = FUN_1400077e8(uVar18);
              iVar11 = FUN_140008a88(uVar12);
              fVar36 = (float)FUN_140091658(1000,((uint)*(byte *)((longlong)param_6 + 0xb) +
                                                 (uint)*(byte *)((longlong)param_6 + 10)) * 100 +
                                                 iVar11);
              fVar43 = fVar36 * 3.0 * fVar43;
              DAT_14050be90 = DAT_14050be90 + 253202.0;
            }
            local_8a8[0] = 0.0;
            local_8a8[1] = 0.0;
            lVar19 = FUN_1401b4b80();
            fVar36 = local_1180;
            local_898 = *(float *)(lVar19 + 0x20);
            local_894 = *(undefined4 *)(lVar19 + 0x24);
            uVar33 = (longlong)(int)local_1180 / (longlong)*(int *)(lVar17 + 0x80);
            uVar1 = (longlong)(int)local_1180 % (longlong)*(int *)(lVar17 + 0x80);
            local_1190 = 0;
            local_1198 = &DAT_140409480;
            local_11a0 = 0;
            local_11b0 = local_8a8;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11c8 = 0;
            local_11d0 = &local_898;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)uVar33);
            local_11c0 = (float)uVar13;
            local_11a8 = bVar6;
            FUN_1400826b4(lVar17,uVar1 & 0xffffffff,uVar33 & 0xffffffff,uVar1 & 0xffffffff);
            fVar44 = (fVar44 + fVar45 * 9.0 + fVar43) - (fVar43 + fVar43);
            lVar19 = FUN_1401b4b80();
            fVar45 = *(float *)(lVar19 + 0x20) * 6.0;
            lVar19 = local_1170;
            if (bVar6 == 0) {
              fVar31 = fVar31 - fVar45;
            }
            else {
              fVar31 = fVar31 + fVar45;
            }
          }
          else {
            sVar7 = FUN_140292ca0(param_6);
            if (sVar7 != 0xcc0) goto LAB_1402b4e43;
            DAT_14050be8c = DAT_14050be8c + 0x5a;
            lVar19 = FUN_1401b4b80();
            fVar36 = *(float *)(lVar19 + 0x24);
            uVar18 = FUN_1400a2050();
            uVar12 = FUN_1400077e8(uVar18);
            iVar11 = FUN_140008a88(uVar12);
            fVar45 = (float)FUN_140091658(2000,((uint)*(byte *)((longlong)param_6 + 0xb) +
                                               (uint)*(byte *)((longlong)param_6 + 10)) * 100 +
                                               iVar11);
            fVar36 = fVar45 * 10.0 * fVar36;
            if (fVar36 < 0.0) {
              fVar36 = fVar36 / 10.0;
              DAT_14050be8c = DAT_14050be8c + 0x49;
            }
            fVar44 = fVar44 - fVar36;
            DAT_14050be90 = DAT_14050be90 + 3.0;
            lVar19 = local_1170;
            fVar36 = local_1180;
          }
        }
        local_1178 = '\0';
        DAT_14050be8c = DAT_14050be8c + 0x21;
        if ((piVar35[0x16] == 0x14) && (uVar13 == 0xffffffff)) {
          lVar20 = FUN_1400a20d8();
          uVar13 = *(uint *)(((ulonglong)local_1184 + 1) * 0x378 + *(longlong *)(lVar20 + 8) + 0xc4)
          ;
          local_1150 = (ulonglong)uVar13;
          local_1178 = '\x01';
        }
        if (((param_7 == '\0') ||
            (iVar11 = FUN_14029b208(*(undefined8 *)(lVar19 + 8)), iVar11 != 0x22)) ||
           ((*(char *)(lVar19 + 0x23a8) == '\0' &&
            ((0x1c < (uint)piVar35[1] || ((0x10c40000U >> (piVar35[1] & 0x1fU) & 1) == 0)))))) {
          local_828[0] = 0.0;
          local_828[1] = 0.0;
          lVar20 = FUN_1401b4b80();
          local_818 = *(float *)(lVar20 + 0x20);
          local_814 = *(undefined4 *)(lVar20 + 0x24);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          local_11a8 = (byte)local_1188;
          local_11b0 = local_828;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c8 = 0;
          local_11d0 = &local_818;
          local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)fVar36 / *(int *)(lVar17 + 0x80));
          local_11c0 = (float)uVar13;
          FUN_1400826b4(lVar17);
          DAT_14050be90 = DAT_14050be90 + 8.0;
          uVar28 = local_1188;
          if ((param_6 != (int *)0x0) &&
             (((sVar7 = FUN_140292ca0(param_6), uVar28 = local_1188, sVar7 == 0xb82 &&
               (cVar5 = FUN_1402ac538(lVar19,param_6), uVar28 = local_1188, cVar5 != '\0')) &&
              ((int)fVar36 / *(int *)(lVar17 + 0x80) == 7)))) {
            DAT_14050be8c = DAT_14050be8c + 0x5d;
            local_808[0] = 0.0;
            local_808[1] = 0.0;
            lVar19 = FUN_1401b4b80(0,(longlong)(int)fVar36 % (longlong)*(int *)(lVar17 + 0x80) &
                                     0xffffffff);
            uVar28 = local_1188;
            local_7f8 = *(float *)(lVar19 + 0x20);
            local_7f4 = *(undefined4 *)(lVar19 + 0x24);
            local_1190 = 0;
            local_1198 = &DAT_140409480;
            local_11a0 = 0;
            local_11a8 = (byte)local_1188;
            local_11b0 = local_808;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11c8 = 0;
            local_11d0 = &local_7f8;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,6);
            local_11c0 = (float)uVar13;
            FUN_1400826b4(lVar17);
            if (DAT_14050be90 < 176.211) {
              DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
            }
          }
        }
        else {
          if (*piVar35 == 0x1498) {
            for (fVar31 = fVar31 * 0.03125 * 5.0 + *(float *)(lVar19 + 0x1968) +
                          fVar44 * 0.03125 * 8.0; 360.0 <= fVar31; fVar31 = fVar31 + -360.0) {
              DAT_14050be90 = DAT_14050be90 + 231049.0;
            }
            local_11d0 = &local_117c;
            local_11d8 = &local_1154;
            FUN_1402c1094();
            uVar13 = (((int)local_117c * 0x100 + (int)local_1154) * 0x100 + (int)local_1158) * 0x100
                     + 0xff;
            local_1150 = (ulonglong)uVar13;
            uVar18 = FUN_1400a2050();
            uVar12 = FUN_1400077e8(uVar18);
            FUN_140008a88(uVar12);
            local_888[0] = 0.0;
            local_888[1] = 0.0;
            lVar19 = FUN_1401b4b80();
            local_878 = *(float *)(lVar19 + 0x20);
            local_874 = *(undefined4 *)(lVar19 + 0x24);
            FUN_1401b4b80();
            FUN_1401b4b80();
            local_11a8 = (byte)local_1188;
            local_11b0 = local_888;
            local_11c8 = 1;
            local_11d0 = &local_878;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,
                                           (uint)*(byte *)((longlong)piVar35 + 0x61));
          }
          else {
            if (*piVar35 == 0x148a) {
              uVar18 = FUN_1400a2050();
              uVar12 = FUN_1400077e8(uVar18);
              FUN_140008a88(uVar12);
              if (DAT_14050be90 < 95.7842) {
                DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
              }
              local_868[0] = 0.0;
              local_868[1] = 0.0;
              lVar19 = FUN_1401b4b80();
              local_858 = *(float *)(lVar19 + 0x20);
              local_854 = *(undefined4 *)(lVar19 + 0x24);
              FUN_1401b4b80();
              FUN_1401b4b80();
              local_1198 = (undefined *)0x0;
              local_11a8 = (byte)local_1188;
              local_11b0 = local_868;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11d0 = &local_858;
              local_11d8 = (float *)CONCAT44(local_11d8._4_4_,
                                             (uint)*(byte *)((longlong)piVar35 + 0x61));
              local_11c0 = (float)uVar13;
              goto LAB_1402b0958;
            }
            local_848[0] = 0.0;
            local_848[1] = 0.0;
            lVar19 = FUN_1401b4b80();
            local_838 = *(float *)(lVar19 + 0x20);
            local_834 = *(undefined4 *)(lVar19 + 0x24);
            local_11a8 = (byte)local_1188;
            local_11b0 = local_848;
            local_11c8 = 0;
            local_11d0 = &local_838;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)fVar36 / *(int *)(lVar17 + 0x80));
          }
          uVar28 = local_1188;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_1190 = 0;
          local_1198 = (undefined *)0x0;
          local_11a0 = 0;
          local_11c0 = (float)uVar13;
          FUN_1400826b4(lVar17);
        }
        bVar6 = (byte)uVar28;
        if (piVar35[0x16] == 0x14) {
          if (local_1178 != '\0') {
            lVar19 = FUN_1400a20d8();
            uVar13 = *(uint *)(((ulonglong)local_1184 + 1) * 0x378 + *(longlong *)(lVar19 + 8) + 200
                              );
            local_1150 = (ulonglong)uVar13;
          }
          fVar36 = (float)((int)fVar36 + 1);
          local_7e8[0] = 0.0;
          local_7e8[1] = 0.0;
          local_1180 = fVar36;
          lVar19 = FUN_1401b4b80();
          local_7d8 = *(float *)(lVar19 + 0x20);
          local_7d4 = *(undefined4 *)(lVar19 + 0x24);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          local_11b0 = local_7e8;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c8 = 0;
          local_11d0 = &local_7d8;
          local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)fVar36 / *(int *)(lVar17 + 0x80));
          local_11c0 = (float)uVar13;
          local_11a8 = bVar6;
          FUN_1400826b4(lVar17);
        }
        if (((param_6 == (int *)0x0) || (piVar35[1] != 0x38)) ||
           ((*(short *)((longlong)param_6 + 6) != 0x148a || (*(longlong *)(param_6 + 10) == 0)))) {
          bVar4 = false;
LAB_1402b55b1:
          bVar3 = bVar4;
          local_1178 = '\0';
        }
        else {
          lVar19 = FUN_140253bf0(*(longlong *)(param_6 + 10),local_188);
          bVar3 = true;
          local_1168 = 1;
          bVar4 = true;
          if (*(longlong *)(lVar19 + 0x10) != 5) goto LAB_1402b55b1;
          local_1178 = '\x01';
        }
        if (bVar3) {
          local_1168 = 0;
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_188);
        }
        if (local_1178 != '\0') {
          uVar18 = FUN_1400a2050();
          uVar14 = FUN_1400077d8(uVar18);
          local_117c = (float)((int)((ulonglong)uVar14 / 200) +
                              (int)(((ulonglong)uVar14 / 200) / 5) * -5);
          if (0 < (int)local_117c) {
            local_117c = (float)((int)local_117c + 1);
          }
          uVar18 = FUN_1400a6ea0();
          local_1148 = FUN_1402a5bcc(uVar18,0x148a,0);
          if (uVar13 == 0x80) {
            DAT_14050be90 = DAT_14050be90 + 9.0;
            local_7c8[0] = 0.0;
            local_7c8[1] = 0.0;
            lVar19 = FUN_1401b4b80();
            local_7b8 = *(float *)(lVar19 + 0x20);
            local_7b4 = *(undefined4 *)(lVar19 + 0x24);
            local_1190 = 0;
            local_1198 = &DAT_140409480;
            local_11a0 = 0;
            local_11b0 = local_7c8;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11c8 = 0;
            local_11d0 = &local_7b8;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,3);
            local_11c0 = (float)uVar13;
            local_11a8 = bVar6;
            FUN_1400826b4();
            DAT_14050be8c = DAT_14050be8c + 1;
          }
          else {
            local_7a8[0] = 0.0;
            local_7a8[1] = 0.0;
            lVar19 = FUN_1401b4b80();
            local_798 = *(float *)(lVar19 + 0x20);
            local_794 = *(undefined4 *)(lVar19 + 0x24);
            local_1190 = 0;
            local_1198 = &DAT_140409480;
            local_11a0 = 0;
            local_11b0 = local_7a8;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11c0 = -NAN;
            local_11c8 = 0;
            local_11d0 = &local_798;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,3);
            local_11a8 = bVar6;
            FUN_1400826b4();
            DAT_14050be90 = DAT_14050be90 + 8.0;
          }
        }
      }
      else {
LAB_1402b3f11:
        if ((param_6 == (int *)0x0) || (1 < piVar35[0x16] - 0x28U)) goto LAB_1402b4059;
        iVar11 = FUN_1402c1318((short)param_6[3],10);
        DAT_14050be8c = DAT_14050be8c + 0x39;
        lVar19 = FUN_1401b4b80();
        local_988 = *(float *)(lVar19 + 0x20) * 16.0 + *param_4;
        if (DAT_14050be90 < 91.4783) {
          DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
        }
        lVar19 = FUN_1401b4b80();
        local_984 = *(float *)(lVar19 + 0x24) * 16.0 + param_4[1];
        lVar19 = FUN_1401b4b80();
        uVar28 = local_1188;
        local_974 = *(float *)(lVar19 + 0x24) * 1.07;
        local_978 = *(float *)(lVar19 + 0x20) * 1.07;
        local_1190 = 0;
        local_1198 = &DAT_140409480;
        local_11a0 = 0;
        local_11a8 = (byte)local_1188;
        local_11b0 = &local_988;
        local_11b8 = (undefined ***)CONCAT44(local_11b8._4_4_,(float)iVar11 - 5.0);
        local_11c8 = 1;
        local_11d0 = &local_978;
        local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)param_3 / *(int *)(lVar17 + 0x80));
        local_11c0 = (float)uVar13;
        FUN_1400826b4();
        DAT_14050be8c = DAT_14050be8c + 1;
        fVar36 = local_1180;
      }
LAB_1402b5911:
      if (((param_5 == 0.0) && (lVar19 = FUN_1400a6e18(), 0.5 < *(float *)(lVar19 + 0x1320))) &&
         (((param_6 != (int *)0x0 && (piVar35[0x16] == 0x13)) || (piVar35[0x16] == 0x2d)))) {
        iVar11 = piVar35[0x43];
        uVar18 = FUN_1400a2050();
        uVar12 = FUN_1400077e8(uVar18);
        iVar15 = FUN_140008a88(uVar12);
        fVar31 = (float)FUN_140091658(iVar11,(iVar11 / 10) * (uint)*(byte *)((longlong)param_6 + 10)
                                             + iVar15 + (iVar11 / 0xd) *
                                                        (uint)*(byte *)((longlong)param_6 + 0xb));
        local_768[0] = 0.0;
        local_768[1] = 0.0;
        lVar19 = FUN_1401b4b80();
        uVar28 = local_1188;
        local_758 = *(float *)(lVar19 + 0x20);
        local_754 = *(undefined4 *)(lVar19 + 0x24);
        local_11c0 = (float)(-(int)((fVar31 + 1.0) * 0.5 * -255.0) - 0x100);
        local_1190 = 0;
        local_1198 = &DAT_140409480;
        local_11a0 = 0;
        local_11a8 = (byte)local_1188;
        local_11b0 = local_768;
        local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
        local_11c8 = 0;
        local_11d0 = &local_758;
        local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)fVar36 / *(int *)(lVar17 + 0x80));
        FUN_1400826b4();
      }
      if (param_6 == (int *)0x0) {
        return;
      }
      if (DAT_14050be90 < 150.844) {
        DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
      }
      lVar19 = local_1170;
      if (param_7 == '\0') {
        if (param_5 == 0.0) {
          sVar7 = FUN_140292ca0(param_6);
          if ((sVar7 == 0xba2) && (lVar19 = FUN_1400a6e18(), 0x1d < *(int *)(lVar19 + 0x1358))) {
            lVar19 = FUN_1400a6e18();
            if (0x26 < *(int *)(lVar19 + 0x1358)) {
              if (DAT_14050be90 < 101.353) {
                DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
              }
              if ((*(longlong *)(param_6 + 10) != 0) &&
                 (*(int *)(*(longlong *)(param_6 + 10) + 0x70) != 0)) {
                local_1148 = 0;
                pfVar21 = (float *)FUN_14028f920(param_6);
                local_109c = pfVar21[1] - 3.0;
                local_10a0 = *pfVar21 - 2.0;
                local_108 = CONCAT44(local_109c,local_10a0);
                local_10a8 = WorldObject::vftable;
                local_1094 = 0;
                local_108c = 0;
                local_1098 = (uint)CONCAT12(1,(short)*(undefined4 *)
                                                      (*(longlong *)(param_6 + 10) + 0x70));
                local_11a0 = 0;
                local_11a8 = 0;
                local_11b0 = (float *)((ulonglong)local_11b0 & 0xffffffffffffff00);
                local_11b8 = &local_10a8;
                local_11c0 = 0.0;
                local_11c8 = local_11c8 & 0xffffff00;
                local_11d0 = (float *)CONCAT44(local_11d0._4_4_,0x3f800000);
                local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
                FUN_1402b8488(local_1170,*(undefined4 *)(*(longlong *)(param_6 + 10) + 0x70),
                              &local_108);
                FUN_14029e150(&local_10a8);
              }
            }
            local_117c = (float)((int)fVar36 - 1);
            if (((byte)(short)param_6[2] >> 6 & 1) != 0) {
              local_117c = fVar36;
            }
            if (((byte)((ushort)(short)param_6[2] >> 9) & 1) != 0) {
              local_748[0] = 0.0;
              local_748[1] = 0.0;
              lVar19 = FUN_1401b4b80();
              local_738 = *(float *)(lVar19 + 0x20);
              local_734 = *(undefined4 *)(lVar19 + 0x24);
              local_1190 = 0;
              local_1198 = &DAT_140409480;
              local_11a0 = 0;
              local_11b0 = local_748;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11c8 = 0;
              local_11d0 = &local_738;
              local_11d8 = (float *)CONCAT44(local_11d8._4_4_,
                                             (int)((int)local_117c + 3U) / *(int *)(lVar17 + 0x80));
              local_11c0 = (float)uVar13;
              local_11a8 = (byte)uVar28;
              FUN_1400826b4();
            }
            lVar19 = *(longlong *)(param_6 + 10);
            if ((lVar19 != 0) && ((*(int *)(lVar19 + 0x70) == 0 || (*(int *)(lVar19 + 0xc) == 0))))
            {
              DAT_14050be8c = DAT_14050be8c + 0x24;
              local_728[0] = 0.0;
              local_728[1] = 0.0;
              lVar19 = FUN_1401b4b80();
              local_718 = *(float *)(lVar19 + 0x20);
              local_714 = *(undefined4 *)(lVar19 + 0x24);
              local_1190 = 0;
              local_1198 = &DAT_140409480;
              local_11a0 = 0;
              local_11b0 = local_728;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11c8 = 0;
              local_11d0 = &local_718;
              local_11d8 = (float *)CONCAT44(local_11d8._4_4_,
                                             (int)((int)local_117c + 2U) / *(int *)(lVar17 + 0x80));
              local_11c0 = (float)uVar13;
              local_11a8 = (byte)uVar28;
              FUN_1400826b4(lVar17);
            }
          }
          sVar7 = FUN_140292ca0(param_6);
          if ((sVar7 == 0x5ca) ||
             (sVar7 = FUN_140292ca0(param_6), lVar19 = local_1170, sVar7 == 0x8cc)) {
            if (DAT_14050be90 < 41.6357) {
              DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
            }
            lVar19 = FUN_1401b4b80();
            fVar31 = *(float *)(lVar19 + 0x24);
            FUN_1401b4b80();
            lVar19 = local_1170;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,fVar31 * 32.0);
            FUN_1402bbe30(local_1170);
          }
          sVar7 = FUN_140292ca0(param_6);
          if (sVar7 == 0x1eb8) {
            lVar20 = FUN_1401b4b80();
            fVar31 = *(float *)(lVar20 + 0x24);
            FUN_1401b4b80();
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,fVar31 * 32.0);
            FUN_1402bc020(lVar19);
          }
          sVar7 = FUN_140292ca0(param_6);
          uVar28 = local_1188;
          if ((sVar7 == 0xe8c) && (*(longlong *)(param_6 + 10) != 0)) {
            FUN_1402bc248(lVar19);
            uVar28 = local_1188;
          }
        }
        sVar7 = FUN_140292ca0(param_6);
        if ((sVar7 == 0x21e) && (param_5 == 0.0)) {
          FUN_1401b4b80();
          if ((byte)uVar28 == 0) {
            FUN_1401b4b80();
          }
          FUN_1401b4b80();
          local_708[0] = 0.0;
          local_708[1] = 0.0;
          lVar19 = FUN_1401b4b80();
          local_6f8 = *(float *)(lVar19 + 0x20);
          local_6f4 = *(undefined4 *)(lVar19 + 0x24);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          local_11b0 = local_708;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c0 = -NAN;
          local_11c8 = 0;
          local_11d0 = &local_6f8;
          local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffff00000000);
          local_11a8 = (byte)uVar28;
          FUN_1400826b4();
        }
        lVar19 = local_1170;
        if (param_8 != '\0') goto LAB_1402b60df;
        if (param_5 == 0.0) {
          sVar7 = FUN_140292ca0(param_6);
          if (sVar7 == 0x1150) {
            DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
            lVar19 = *(longlong *)(param_6 + 10);
            if ((lVar19 != 0) && (*(int *)(lVar19 + 0xc) != 0)) {
              uVar14 = (uint)(*(int *)(lVar19 + 0xc) == 0x392);
              if (*(int *)(lVar19 + 0xc) == 0x398) {
                uVar14 = 1;
              }
              if (*(int *)(lVar19 + 0xc) == 0x396) {
                uVar14 = 2;
              }
              FUN_1401b4b80();
              FUN_1401b4b80();
              local_6e8[0] = 0.0;
              local_6e8[1] = 0.0;
              lVar20 = FUN_1401b4b80();
              lVar19 = local_1170;
              local_6d8 = *(float *)(lVar20 + 0x20);
              local_6d4 = *(undefined4 *)(lVar20 + 0x24);
              local_1190 = 0;
              local_1198 = &DAT_140409480;
              local_11a0 = 0;
              local_11a8 = 0;
              local_11b0 = local_6e8;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11c0 = -NAN;
              local_11c8 = 0;
              local_11d0 = &local_6d8;
              local_11d8 = (float *)CONCAT44(local_11d8._4_4_,uVar14);
              FUN_1400826b4();
              goto LAB_1402b60df;
            }
          }
          goto LAB_1402b60f9;
        }
LAB_1402b6404:
        sVar7 = FUN_140292ca0(param_6);
        if (((sVar7 == 0xc80) && (param_5 == 0.0)) && (*(longlong *)(param_6 + 10) != 0)) {
          local_1158 = (float)(uint)*(byte *)(*(longlong *)(param_6 + 10) + 0x78);
          DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
          lVar20 = FUN_1401b4b80();
          fVar31 = *(float *)(lVar20 + 0x20) * 16.0 + *param_4;
          lVar20 = FUN_1401b4b80();
          fVar44 = *(float *)(lVar20 + 0x24) * 16.0 + param_4[1];
          local_1148 = lVar19 + 0x1990;
          FUN_1400867ec(local_1148,
                        ((uint)*(byte *)((longlong)param_6 + 0xb) *
                         *(int *)(*(longlong *)(lVar19 + 8) + 0x18) +
                        (uint)*(byte *)((longlong)param_6 + 10)) * 0x1f + 0x4543);
          iVar11 = 0;
          if (local_1158 != 0.0) {
            local_117c = (float)((int)((int)local_1158 - 5U) / 5 + 1);
            local_1154 = (float)((uint)local_1158 / 0xc);
            fVar45 = (float)((uint)local_1158 / 0x14);
            local_1164 = fVar45;
            if (fVar45 != 0.0) {
              do {
                fVar43 = 0.0 - ((float)iVar11 * 16.0) / (float)(int)fVar45;
                fVar36 = (fVar43 + 16.0) * 0.0625;
                lVar17 = FUN_1401b4b80();
                local_684 = fVar43 * *(float *)(lVar17 + 0x24) + fVar44;
                local_688 = fVar31;
                lVar17 = FUN_1401b4b80();
                local_674 = fVar36 * *(float *)(lVar17 + 0x24);
                local_678 = fVar36 * *(float *)(lVar17 + 0x20);
                uVar18 = FUN_14019c89c(lVar19 + 200);
                local_1190 = 0;
                local_1198 = &DAT_140409480;
                local_11a0 = 0;
                local_11a8 = 0;
                local_11b0 = &local_688;
                local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
                local_11c0 = -NAN;
                local_11c8 = 1;
                local_11d0 = &local_678;
                local_11d8 = (float *)CONCAT44(local_11d8._4_4_,9);
                FUN_1400826b4(uVar18);
                iVar11 = iVar11 + 1;
              } while (iVar11 < (int)fVar45);
              uVar13 = (uint)local_1150;
              lVar19 = local_1170;
              param_6 = local_10d0;
              lVar17 = local_1128;
              param_4 = local_1118;
              piVar35 = local_1138;
              fVar36 = local_1180;
            }
            lVar20 = local_1148;
            if (0 < (int)local_117c) {
              local_1160 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                           (ulonglong)(uint)local_117c;
              local_108 = lVar19 + 200U;
              do {
                uVar18 = FUN_1402c1bec(lVar20);
                fVar36 = (float)uVar18;
                uVar12 = (undefined4)((ulonglong)extraout_XMM0_Qb >> 0x20);
                auVar39._8_4_ = (int)extraout_XMM0_Qb;
                auVar39._0_8_ = uVar18;
                auVar39._12_4_ = uVar12;
                auVar40._4_12_ = auVar39._4_12_;
                fVar45 = (fVar36 + 15.0) * 0.5;
                if (fVar36 < 0.0) {
                  fVar45 = fVar45 * 1.2;
                }
                auVar41._4_4_ = (int)((ulonglong)uVar18 >> 0x20);
                auVar41._0_4_ = fVar45;
                auVar41._8_4_ = (int)extraout_XMM0_Qb;
                auVar41._12_4_ = uVar12;
                auVar42._4_12_ = auVar41._4_12_;
                auVar42._0_4_ = fVar45 + 1.0;
                auVar40._0_4_ = fVar45 * -1.2;
                fVar45 = (float)FUN_1402c1bec(lVar20,auVar40._0_8_,auVar42._0_8_);
                uVar18 = FUN_1400a2050();
                uVar12 = FUN_1400077e8(uVar18);
                FUN_140008a88(uVar12);
                FUN_1400867c8(lVar20,0,30000);
                fVar43 = (float)FUN_140091658(1000);
                if (1.0 < fVar43 * 0.75 + 1.25) {
                  DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
                }
                lVar17 = FUN_1401b4b80();
                fVar43 = *(float *)(lVar17 + 0x20);
                lVar17 = FUN_1401b4b80();
                fVar38 = *(float *)(lVar17 + 0x24);
                FUN_1402c1bec(lVar20);
                local_11d0 = (float *)local_1130;
                local_11d8 = &local_1164;
                FUN_1402c1094();
                DAT_14050be8c = DAT_14050be8c + 1;
                local_668 = fVar45 * fVar43 + fVar31;
                local_664 = fVar36 * fVar38 + fVar44;
                lVar17 = FUN_1401b4b80();
                local_658 = *(float *)(lVar17 + 0x20);
                local_654 = *(undefined4 *)(lVar17 + 0x24);
                iVar11 = (local_1130[0] * 0x100 + (int)local_1164) * 0x100 + (int)local_108;
                uVar18 = FUN_14019c89c(lVar19 + 200U);
                local_1190 = 0;
                local_1198 = &DAT_140409480;
                local_11a0 = 0;
                local_11a8 = 0;
                local_11b0 = &local_668;
                local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
                local_11c8 = 1;
                local_11d0 = &local_658;
                local_11d8 = (float *)CONCAT44(local_11d8._4_4_,9);
                local_11c0 = (float)(iVar11 * 0x100 + 0xff);
                FUN_1400826b4(uVar18);
                local_1160 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                             ((longlong)local_1160 - 1);
              } while (local_1160 !=
                       (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0);
              local_1160 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0;
              lVar19 = local_1170;
              param_6 = local_10d0;
              lVar17 = local_1128;
              param_4 = local_1118;
              piVar35 = local_1138;
              fVar36 = local_1180;
            }
            lVar20 = local_1148;
            if ((int)local_117c < 0x14) {
              uVar33 = (ulonglong)(0x14 - (int)local_117c);
              do {
                FUN_1402c1bec(lVar20);
                FUN_1402c1bec(lVar20);
                DAT_14050be8c = DAT_14050be8c + 0x19;
                FUN_1400867c8(lVar20,0,30000);
                FUN_1402c1bec();
                uVar33 = uVar33 - 1;
                lVar19 = local_1170;
                param_4 = local_1118;
                piVar35 = local_1138;
              } while (uVar33 != 0);
            }
            lVar20 = local_1148;
            local_117c = 0.0;
            if (0 < (int)local_1154) {
              do {
                if (((uint)local_117c & 1) == 0) {
                  if (DAT_14050be90 < 124.207) {
                    DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
                  }
                  fVar36 = (float)FUN_1402c1bec(lVar20);
                }
                else {
                  fVar36 = (float)FUN_1402c1bec(lVar20);
                  DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
                }
                if (fVar36 < 0.0) {
                  DAT_14050be90 = DAT_14050be90 + 6.0;
                }
                uVar13 = (uint)local_117c & 0x80000003;
                if ((int)uVar13 < 0) {
                  uVar13 = (uVar13 - 1 | 0xfffffffc) + 1;
                }
                if ((int)uVar13 < 2) {
                  DAT_14050be90 = DAT_14050be90 + 8.0;
                }
                else {
                  DAT_14050be8c = DAT_14050be8c + 1;
                }
                fVar38 = (float)FUN_1402c1bec(lVar20);
                lVar17 = FUN_1401b4b80();
                fVar45 = *(float *)(lVar17 + 0x20);
                lVar17 = FUN_1401b4b80();
                fVar43 = *(float *)(lVar17 + 0x24);
                FUN_1402c1bec(lVar20);
                local_11d0 = (float *)&local_108;
                local_11d8 = (float *)local_1130;
                FUN_1402c1094();
                local_648 = fVar38 * fVar45 + fVar31;
                local_644 = (fVar36 + 2.0) * fVar43 + fVar44;
                lVar17 = FUN_1401b4b80();
                local_638 = *(float *)(lVar17 + 0x20);
                local_634 = *(undefined4 *)(lVar17 + 0x24);
                iVar11 = ((int)local_108 * 0x100 + local_1130[0]) * 0x100 + (int)local_1164;
                uVar18 = FUN_14019c89c(lVar19 + 200);
                local_1190 = 0;
                local_1198 = &DAT_140409480;
                local_11a0 = 0;
                local_11a8 = 0;
                local_11b0 = &local_648;
                local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
                local_11c8 = 1;
                local_11d0 = &local_638;
                local_11d8 = (float *)CONCAT44(local_11d8._4_4_,9);
                local_11c0 = (float)(iVar11 * 0x100 + 0xff);
                FUN_1400826b4(uVar18);
                DAT_14050be90 = DAT_14050be90 + 37648.5;
                local_117c = (float)((int)local_117c + 1);
              } while ((int)local_117c < (int)local_1154);
              uVar13 = (uint)local_1150;
              lVar17 = local_1128;
              param_4 = local_1118;
              piVar35 = local_1138;
              fVar36 = local_1180;
            }
            lVar19 = local_1170;
            if (local_1158 == 1.4013e-43) {
              local_628[0] = 0.0;
              local_628[1] = 0.0;
              lVar19 = FUN_1401b4b80();
              local_618 = *(float *)(lVar19 + 0x20);
              local_614 = *(undefined4 *)(lVar19 + 0x24);
              FUN_1401b4b80();
              lVar19 = local_1170;
              uVar18 = FUN_14019c89c(local_1170 + 200);
              local_1190 = 0;
              local_1198 = &DAT_140409480;
              local_11a0 = 0;
              local_11a8 = 0;
              local_11b0 = local_628;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11c0 = -NAN;
              local_11c8 = 1;
              local_11d0 = &local_618;
              local_11d8 = (float *)CONCAT44(local_11d8._4_4_,9);
              FUN_1400826b4(uVar18,1,&DAT_140409480,1);
            }
          }
          fVar45 = (float)FUN_140292610(param_6);
          if ((((1.0 <= fVar45) && (*(longlong *)(param_6 + 10) != 0)) &&
              ((*(byte *)(*(longlong *)(param_6 + 10) + 9) & 1) == 0)) &&
             ((iVar11 = FUN_14029b208(*(undefined8 *)(lVar19 + 8)), iVar11 != 0xc &&
              (iVar11 = FUN_14029b208(*(undefined8 *)(lVar19 + 8)), iVar11 != 0xd)))) {
            lVar20 = FUN_1401b4b80();
            fVar45 = *(float *)(lVar20 + 0x20);
            fVar43 = (float)FUN_1402c1bec(lVar19 + 0x1990);
            DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
            lVar20 = FUN_1401b4b80();
            local_604 = *(float *)(lVar20 + 0x24) * 13.0 + fVar44;
            DAT_14050be8c = DAT_14050be8c + 0xf;
            local_608 = fVar43 * fVar45 + fVar31;
            lVar20 = FUN_1401b4b80();
            fVar31 = *(float *)(lVar20 + 0x20);
            fVar44 = *(float *)(lVar20 + 0x24);
            fVar45 = (float)FUN_14009045c(3000);
            local_5f8 = fVar45 * 0.1 + 1.0;
            local_5f4 = local_5f8 * fVar44;
            local_5f8 = local_5f8 * fVar31;
            fVar31 = (float)FUN_14009045c(0x8fc);
            uVar18 = FUN_14019c89c(lVar19 + 200);
            local_1190 = 0;
            local_1198 = &DAT_140409480;
            local_11a0 = 0;
            local_11a8 = 0;
            local_11b0 = &local_608;
            local_11b8 = (undefined ***)CONCAT44(local_11b8._4_4_,fVar31 * 10.0);
            local_11c0 = -NAN;
            local_11c8 = 1;
            local_11d0 = &local_5f8;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,9);
            FUN_1400826b4(uVar18);
          }
        }
        else if (((piVar35[1] == 0x58) && (*(longlong *)(param_6 + 10) != 0)) &&
                ((*(int *)(*(longlong *)(param_6 + 10) + 0x7c) != 0 && (param_5 == 0.0)))) {
          puVar23 = (undefined4 *)FUN_14028f920(param_6,local_430);
          *(undefined4 *)(lVar19 + 0x1398) = *puVar23;
          *(undefined4 *)(lVar19 + 0x139c) = puVar23[1];
          *(float *)(lVar19 + 0x139c) = *(float *)(lVar19 + 0x139c) + 14.0;
          *(char *)(lVar19 + 0x13cd) = (char)local_1188;
          iVar11 = FUN_1402d3d58();
          if (iVar11 % 100 == 0x4d) {
            DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
          }
          uVar12 = FUN_1402970b0(*(undefined8 *)(param_6 + 10));
          *(undefined4 *)(lVar19 + 0x138c) = uVar12;
          lVar19 = lVar19 + 0x168;
          FUN_1400b7ab4(lVar19,*(undefined8 *)(*(longlong *)(param_6 + 10) + 0xb0));
          DAT_14050be8c = DAT_14050be8c + 1;
          uVar12 = FUN_14025ca68(*(undefined8 *)(*(longlong *)(param_6 + 10) + 0xb0));
          FUN_1400b7fc8(lVar19,uVar12);
          uVar12 = FUN_14025ca5c(*(undefined8 *)(*(longlong *)(param_6 + 10) + 0xb0));
          *(undefined4 *)(local_1170 + 0x1378) = uVar12;
          *(int *)(local_1170 + 0x14c0) = *(int *)(*(longlong *)(param_6 + 10) + 0x7c) + -1;
          *(undefined4 *)(local_1170 + 5000) = *(undefined4 *)(*(longlong *)(param_6 + 10) + 0x70);
          *(undefined1 *)(local_1170 + 0x1438) = 0;
          uVar18 = FUN_1400f0780();
          local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffff00000000);
          FUN_1400dd9e0(uVar18,lVar19);
          DAT_14050be90 = DAT_14050be90 + 2.0;
        }
        if (((piVar35[1] == 0x53) && (*(longlong *)(param_6 + 10) != 0)) && (param_5 == 0.0)) {
          lVar19 = FUN_1400a6e18();
          if (0.5 < *(float *)(lVar19 + 0x1320)) {
            FUN_1401b4b80();
            lVar19 = FUN_1401b4b80();
            local_5e4 = *(float *)(lVar19 + 0x20) * 5.0 + param_4[1];
            local_5e8 = *(float *)(lVar19 + 0x20) * 6.0 + *param_4;
            uVar12 = *(undefined4 *)(*(longlong *)(param_6 + 10) + 0xc);
            uVar18 = FUN_1400a20d8();
            uVar18 = FUN_140278860(uVar18,uVar12);
            local_11c0 = 0.0;
            local_11c8 = 0;
            local_11d0 = (float *)((ulonglong)local_11d0 & 0xffffffff00000000);
            local_11d8._0_4_ = 0xffffffff;
            FUN_140234710(uVar18,&local_5e8);
            FUN_1401b4b80();
            lVar19 = FUN_1401b4b80();
            local_5d4 = *(float *)(lVar19 + 0x20) * 5.0 + param_4[1];
            local_5d8 = *(float *)(lVar19 + 0x20) * 18.0 + *param_4;
            uVar12 = *(undefined4 *)(*(longlong *)(param_6 + 10) + 0x7c);
            uVar18 = FUN_1400a20d8();
            uVar18 = FUN_140278860(uVar18,uVar12);
            local_11c0 = 0.0;
            local_11c8 = 0;
            local_11d0 = (float *)((ulonglong)local_11d0 & 0xffffffff00000000);
            local_11d8._0_4_ = 0xffffffff;
            FUN_140234710(uVar18,&local_5d8);
            DAT_14050be90 = DAT_14050be90 + 6.0;
            FUN_1401b4b80();
            lVar19 = FUN_1401b4b80();
            local_5c4 = *(float *)(lVar19 + 0x20) * 20.0 + param_4[1];
            local_5c8 = *(float *)(lVar19 + 0x20) * 6.0 + *param_4;
            uVar12 = *(undefined4 *)(*(longlong *)(param_6 + 10) + 0x70);
            uVar18 = FUN_1400a20d8();
            uVar18 = FUN_140278860(uVar18,uVar12);
            local_11c0 = 0.0;
            local_11c8 = 0;
            local_11d0 = (float *)((ulonglong)local_11d0 & 0xffffffff00000000);
            local_11d8._0_4_ = 0xffffffff;
            FUN_140234710(uVar18,&local_5c8);
            FUN_1401b4b80();
            lVar19 = FUN_1401b4b80();
            local_5b4 = *(float *)(lVar19 + 0x20) * 20.0 + param_4[1];
            local_5b8 = *(float *)(lVar19 + 0x20) * 18.0 + *param_4;
            uVar12 = FUN_1402970b0(*(undefined8 *)(param_6 + 10));
            uVar18 = FUN_1400a20d8();
            uVar18 = FUN_140278860(uVar18,uVar12);
            local_11c0 = 0.0;
            local_11c8 = 0;
            local_11d0 = (float *)((ulonglong)local_11d0 & 0xffffffff00000000);
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,0xffffffff);
            FUN_140234710(uVar18,&local_5b8);
          }
          FUN_1401b4b80();
          lVar19 = FUN_1401b4b80();
          local_5a4 = *(float *)(lVar19 + 0x20) * 4.0 + param_4[1];
          local_5a8 = *(float *)(lVar19 + 0x20) * 5.0 + *param_4;
          uVar12 = *(undefined4 *)(*(longlong *)(param_6 + 10) + 0xc);
          uVar18 = FUN_1400a20d8();
          uVar18 = FUN_140278860(uVar18,uVar12);
          local_11c0 = 0.0;
          local_11c8 = 0;
          local_11d0 = (float *)((ulonglong)local_11d0 & 0xffffffff00000000);
          local_11d8._0_4_ = 0xffffffff;
          FUN_140234710(uVar18,&local_5a8);
          FUN_1401b4b80();
          lVar19 = FUN_1401b4b80();
          local_594 = *(float *)(lVar19 + 0x20) * 4.0 + param_4[1];
          local_598 = *(float *)(lVar19 + 0x20) * 17.0 + *param_4;
          uVar12 = *(undefined4 *)(*(longlong *)(param_6 + 10) + 0x7c);
          uVar18 = FUN_1400a20d8();
          uVar18 = FUN_140278860(uVar18,uVar12);
          local_11c0 = 0.0;
          local_11c8 = 0;
          local_11d0 = (float *)((ulonglong)local_11d0 & 0xffffffff00000000);
          local_11d8._0_4_ = 0xffffffff;
          FUN_140234710(uVar18,&local_598);
          FUN_1401b4b80();
          lVar19 = FUN_1401b4b80();
          local_584 = *(float *)(lVar19 + 0x20) * 19.0 + param_4[1];
          local_588 = *(float *)(lVar19 + 0x20) * 5.0 + *param_4;
          uVar12 = *(undefined4 *)(*(longlong *)(param_6 + 10) + 0x70);
          uVar18 = FUN_1400a20d8();
          uVar18 = FUN_140278860(uVar18,uVar12);
          local_11c0 = 0.0;
          local_11c8 = 0;
          local_11d0 = (float *)((ulonglong)local_11d0 & 0xffffffff00000000);
          local_11d8._0_4_ = 0xffffffff;
          FUN_140234710(uVar18,&local_588);
          FUN_1401b4b80();
          lVar19 = FUN_1401b4b80();
          local_574 = *(float *)(lVar19 + 0x20) * 19.0 + param_4[1];
          local_578 = *(float *)(lVar19 + 0x20) * 17.0 + *param_4;
          uVar12 = FUN_1402970b0(*(undefined8 *)(param_6 + 10));
          uVar18 = FUN_1400a20d8();
          uVar18 = FUN_140278860(uVar18,uVar12);
          local_11c0 = 0.0;
          local_11c8 = 0;
          local_11d0 = (float *)((ulonglong)local_11d0 & 0xffffffff00000000);
          local_11d8 = (float *)CONCAT44(local_11d8._4_4_,0xffffffff);
          FUN_140234710(uVar18,&local_578);
          DAT_14050be8c = DAT_14050be8c + 1;
        }
        uVar14 = local_1188;
        if ((((piVar35[1] == 0x57) && (*(longlong *)(param_6 + 10) != 0)) && (param_5 == 0.0)) &&
           (*(int *)(*(longlong *)(param_6 + 10) + 0x7c) != 0)) {
          lVar19 = FUN_1401b4b80();
          fVar31 = *(float *)(lVar19 + 0x20);
          DAT_14050be90 = DAT_14050be90 + 9.0;
          uVar12 = *(undefined4 *)(*(longlong *)(param_6 + 10) + 0x7c);
          uVar18 = FUN_1400a20d8();
          local_1160 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                       FUN_1402788a8(uVar18,uVar12);
          FUN_1402c1f2c(&local_1110,*(undefined4 *)local_1160);
          lVar19 = FUN_1400a6e18();
          uVar14 = local_1188;
          if (0.5 < *(float *)(lVar19 + 0x1320)) {
            local_564 = (local_110c + 5.8) * fVar31 + param_4[1];
            local_568 = (local_1110 + 5.8) * fVar31 + *param_4;
            local_11c8 = (local_1188 & 0xff) << 4;
            local_11c0 = 0.0;
            local_11d0 = (float *)((ulonglong)local_11d0 & 0xffffffff00000000);
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,0xffffffff);
            FUN_140234710(local_1160,&local_568,fVar31 * 0.7,100);
          }
          local_554 = (local_110c + 4.8) * fVar31 + param_4[1];
          local_558 = (local_1110 + 4.8) * fVar31 + *param_4;
          local_11c8 = (uVar14 & 0xff) << 4;
          local_11c0 = 0.0;
          local_11d0 = (float *)((ulonglong)local_11d0 & 0xffffffff00000000);
          local_11d8 = (float *)CONCAT44(local_11d8._4_4_,0xffffffff);
          FUN_140234710(local_1160,&local_558);
        }
        if (piVar35[1] == 0x42) {
          if (*(longlong *)(param_6 + 10) == 0) {
            iVar11 = (int)local_108;
          }
          else {
            iVar11 = FUN_1402970b0();
          }
          iVar11 = (iVar11 * 0xff) / 1000;
          if (0xff < iVar11) {
            iVar11 = 0xff;
          }
          local_108 = CONCAT44(local_108._4_4_,iVar11);
          if (0 < iVar11) {
            iVar11 = FUN_14008c41c(2);
            if (iVar11 == 0) {
              local_1188 = CONCAT31(local_1188._1_3_,(char)uVar14 == '\0');
            }
            iVar11 = FUN_14008c444((int)local_108 / 2,local_108 & 0xffffffff);
            local_548[0] = 0.0;
            local_548[1] = 0.0;
            lVar19 = FUN_1401b4b80();
            local_538 = *(float *)(lVar19 + 0x20);
            local_534 = *(undefined4 *)(lVar19 + 0x24);
            local_11c0 = (float)(iVar11 - 0x100);
            uVar33 = (longlong)(int)fVar36 / (longlong)*(int *)(lVar17 + 0x80);
            uVar1 = (longlong)(int)((int)fVar36 + 1) % (longlong)*(int *)(lVar17 + 0x80);
            local_1190 = 0;
            local_1198 = &DAT_140409480;
            local_11a0 = 0;
            local_11a8 = (byte)local_1188;
            local_11b0 = local_548;
            local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
            local_11c8 = 0;
            local_11d0 = &local_538;
            local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)uVar33);
            FUN_1400826b4(lVar17,uVar1 & 0xffffffff,uVar33 & 0xffffffff,uVar1 & 0xffffffff);
            DAT_14050be90 = DAT_14050be90 + 4.0;
          }
        }
      }
      else {
LAB_1402b60df:
        if (param_5 == 0.0) {
          if (param_7 == '\0') {
LAB_1402b60f9:
            sVar7 = FUN_140292ca0(param_6);
            lVar19 = local_1170;
            if (((sVar7 != 0xdc8) || (lVar20 = *(longlong *)(param_6 + 10), lVar20 == 0)) ||
               (*(int *)(lVar20 + 0x7c) == 0)) goto LAB_1402b6404;
            iVar11 = *(int *)(lVar20 + 0x7c);
            uVar18 = FUN_1400a20d8();
            lVar19 = FUN_140278860(uVar18,(iVar11 / 2) * 2 + 1);
            lVar20 = FUN_1400a6e18();
            if (0.5 < *(float *)(lVar20 + 0x1320)) {
              local_6c8 = 0;
              local_6c4 = 0;
              lVar20 = FUN_1401b4b80();
              local_6b8 = *(undefined4 *)(lVar20 + 0x20);
              local_6b4 = *(undefined4 *)(lVar20 + 0x24);
              iVar11 = (int)fVar36 / *(int *)(lVar17 + 0x80) + 1;
              uVar33 = (longlong)(int)fVar36 % (longlong)*(int *)(lVar17 + 0x80);
              local_1190 = 0;
              local_1198 = &DAT_140409480;
              local_11a0 = 0;
              local_11a8 = 0;
              local_11b0 = (float *)&local_6c8;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11c0 = *(float *)(lVar19 + 0xc4);
              local_11c8 = 0;
              local_11d0 = (float *)&local_6b8;
              local_11d8._0_4_ = iVar11;
              FUN_1400826b4(lVar17,uVar33 & 0xffffffff,iVar11,uVar33 & 0xffffffff);
              local_6a8[0] = 0.0;
              local_6a8[1] = 0.0;
              lVar20 = FUN_1401b4b80();
              local_698 = *(float *)(lVar20 + 0x20);
              local_694 = *(undefined4 *)(lVar20 + 0x24);
              iVar11 = (int)fVar36 / *(int *)(lVar17 + 0x80) + 2;
              uVar33 = (longlong)(int)fVar36 % (longlong)*(int *)(lVar17 + 0x80);
              local_1190 = 0;
              local_1198 = &DAT_140409480;
              local_11a0 = 0;
              local_11a8 = 0;
              local_11b0 = local_6a8;
              local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
              local_11c0 = *(float *)(lVar19 + 200);
              local_11c8 = 0;
              local_11d0 = &local_698;
              local_11d8 = (float *)CONCAT44(local_11d8._4_4_,iVar11);
              FUN_1400826b4(lVar17,uVar33 & 0xffffffff,iVar11,uVar33 & 0xffffffff);
              if (DAT_14050be90 < 54.529) {
                DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
              }
            }
            local_1130[0] = 0;
            local_1130[1] = 0;
            lVar20 = FUN_1400a6e18();
            lVar19 = local_1170;
            if (0.25 < *(float *)(lVar20 + 0x1320)) {
              pfVar21 = (float *)FUN_14028f8e4(param_6,local_440);
              lVar19 = local_1170;
              local_108 = CONCAT44(pfVar21[1] + 15.0,*pfVar21 + 18.0);
              DAT_14050be8c = DAT_14050be8c + 1;
              local_11a0 = 1;
              local_11a8 = 1;
              local_11b0 = (float *)CONCAT71(local_11b0._1_7_,1);
              local_11b8 = (undefined ***)0x0;
              local_11c0 = 8.96831e-44;
              local_11c8 = local_11c8 & 0xffffff00;
              local_11d0 = (float *)CONCAT44(local_11d0._4_4_,0x3f800000);
              local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
              FUN_1402b8488(local_1170,*(undefined4 *)(*(longlong *)(param_6 + 10) + 0x7c),
                            &local_108,local_1130);
            }
            pfVar21 = (float *)FUN_14028f8e4(param_6,local_458);
            local_108 = CONCAT44(pfVar21[1] + 13.0,*pfVar21 + 16.0);
            local_11a0 = 1;
            local_11a8 = 1;
            local_11b0 = (float *)CONCAT71(local_11b0._1_7_,1);
            local_11b8 = (undefined ***)0x0;
            local_11c0 = 0.0;
            local_11c8 = local_11c8 & 0xffffff00;
            local_11d0 = (float *)CONCAT44(local_11d0._4_4_,0x3f800000);
            local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffffffffff00);
            FUN_1402b8488(lVar19,*(undefined4 *)(*(longlong *)(param_6 + 10) + 0x7c),&local_108);
            goto LAB_1402b63f2;
          }
        }
        else {
LAB_1402b63f2:
          if (param_7 == '\0') goto LAB_1402b6404;
        }
      }
      if (((((local_1184 == 0xb82) && (lVar17 = FUN_1400a6e18(), 0.5 <= *(float *)(lVar17 + 0x1320))
            ) && ((DAT_14050be8c = DAT_14050be8c + 1, param_7 == '\0' &&
                  ((param_8 == '\0' && (param_5 == 0.0)))))) && (*(longlong *)(param_6 + 10) != 0))
         && (*(int *)(*(longlong *)(param_6 + 10) + 0xc) != 0)) {
        DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
        FUN_1401b4b80();
        local_1060 = *param_4;
        local_105c = param_4[1];
        uVar12 = *(undefined4 *)(*(longlong *)(param_6 + 10) + 0xc);
        uVar18 = FUN_1400a20d8();
        uVar18 = FUN_140278860(uVar18,uVar12);
        local_11c0 = 0.0;
        local_11c8 = 2;
        local_11d0 = (float *)CONCAT44(local_11d0._4_4_,1);
        local_11d8 = (float *)CONCAT44(local_11d8._4_4_,0xffffffff);
        FUN_140234710(uVar18,&local_1060);
        iVar11 = FUN_1402d3d58();
        if (iVar11 % 100 == 0x62) {
          DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
        }
      }
      lVar17 = local_1170;
      if ((piVar35[1] - 0x45U & 0xfffffffd) == 0) {
        iVar11 = FUN_1402a2228(*(longlong *)(local_1170 + 8) + 0x10,param_6,2);
        DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
        uVar18 = FUN_1400a6ea0();
        lVar19 = FUN_1402a5bcc(uVar18,0xcbc,0);
        local_1050[0] = 0.0;
        local_1050[1] = 0.0;
        lVar20 = FUN_1401b4b80();
        local_1040 = *(float *)(lVar20 + 0x20);
        local_103c = *(undefined4 *)(lVar20 + 0x24);
        uVar28 = iVar11 >> 0x1f & 7;
        uVar14 = iVar11 + uVar28;
        uVar33 = (longlong)(int)(((uVar14 & 7) - uVar28) + 8) % (longlong)*(int *)(lVar19 + 0x80);
        local_1190 = 0;
        local_1198 = &DAT_140409480;
        local_11a0 = 0;
        local_11a8 = 0;
        local_11b0 = local_1050;
        local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
        local_11c8 = 0;
        local_11d0 = &local_1040;
        local_11d8 = (float *)CONCAT44(local_11d8._4_4_,(int)uVar14 >> 3);
        local_11c0 = (float)uVar13;
        FUN_1400826b4(lVar19,uVar33 & 0xffffffff,7,uVar33 & 0xffffffff);
      }
      bVar4 = false;
      if (((param_5 == 0.0) && (piVar35[1] == 0x4a)) && (*(longlong *)(param_6 + 10) != 0)) {
        uVar14 = local_1168;
        if (*(longlong *)(lVar17 + 0x2378) == 0) {
LAB_1402b798c:
          bVar4 = true;
        }
        else {
          uVar18 = FUN_140253bf0(*(longlong *)(param_6 + 10),local_1e8);
          uVar14 = local_1168 | 2;
          cVar5 = FUN_14021b2fc(uVar18,lVar17 + 0x2380);
          if (cVar5 != '\0') goto LAB_1402b798c;
        }
        if ((uVar14 & 2) != 0) {
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1e8);
        }
        if (bVar4) {
          local_1160 = local_388;
          uVar18 = FUN_140253bf0(*(undefined8 *)(param_6 + 10),local_1a8);
          uVar18 = FUN_1400118c4(local_1c8,"interface/flags/",uVar18);
          uVar18 = FUN_1400313b0(local_388,uVar18,".rttex");
          uVar29 = FUN_1400a6e18();
          FUN_1400a5b5c(uVar29,local_2a8,uVar18);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1c8);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1a8);
          uVar18 = FUN_140008a6c();
          lVar19 = FUN_14006970c(uVar18,local_2a8,0);
          *(longlong *)(lVar17 + 0x2378) = lVar19;
          DAT_14050be90 = DAT_14050be90 + 105400.0;
          if (lVar19 != 0) {
            FUN_140080d10(lVar19,0);
          }
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_2a8);
        }
        if (*(longlong *)(lVar17 + 0x2378) != 0) {
          if ((*(byte *)(param_6 + 2) >> 5 & 1) == 0) {
            lVar19 = FUN_1401b4b80();
            fVar36 = *(float *)(lVar19 + 0x20) * 12.0;
          }
          else {
            lVar19 = FUN_1401b4b80();
            fVar36 = *(float *)(lVar19 + 0x20) * 4.0;
          }
          *param_4 = fVar36 + *param_4;
          lVar19 = FUN_1401b4b80();
          param_4[1] = *(float *)(lVar19 + 0x24) * 3.0 + param_4[1];
          bVar6 = *(byte *)(param_6 + 2);
          local_1030[0] = 0.0;
          local_1030[1] = 0.0;
          lVar19 = FUN_1401b4b80();
          local_1020 = *(float *)(lVar19 + 0x20);
          local_101c = *(undefined4 *)(lVar19 + 0x24);
          local_1190 = 0;
          local_1198 = &DAT_140409480;
          local_11a0 = 0;
          local_11b0 = local_1030;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11c8 = 0;
          local_11d0 = &local_1020;
          local_11d8 = (float *)((ulonglong)local_11d8 & 0xffffffff00000000);
          local_11c0 = (float)uVar13;
          local_11a8 = bVar6 >> 5 & 1;
          FUN_1400826b4(*(undefined8 *)(lVar17 + 0x2378));
          DAT_14050be8c = DAT_14050be8c + 1;
        }
      }
      uVar9 = FUN_140292ca0(param_6);
      cVar5 = FUN_14027d27c(uVar9);
      if (cVar5 == '\0') {
        uVar9 = FUN_140292ca0(param_6);
        cVar5 = FUN_14027d2bc(uVar9);
        if (cVar5 == '\0') {
          uVar9 = FUN_140292ca0(param_6);
          cVar5 = FUN_14027d1d8(uVar9);
          if ((cVar5 == '\0') || (*(byte *)((longlong)param_6 + 0xb) == 0)) goto LAB_1402b8026;
          lVar19 = (longlong)
                   (int)((*(byte *)((longlong)param_6 + 0xb) - 1) *
                         *(int *)(*(longlong *)(lVar17 + 8) + 0x18) +
                        (uint)*(byte *)((longlong)param_6 + 10)) * 0x80 +
                   *(longlong *)(*(longlong *)(lVar17 + 8) + 0x28);
          DAT_14050be90 = DAT_14050be90 + 11617.6;
          if ((lVar19 == 0) || (cVar5 = Tile_IsPlantedTree(lVar19), cVar5 == '\0'))
          goto LAB_1402b8026;
          uVar9 = FUN_140292ca0(lVar19);
          cVar5 = FUN_14027d224(uVar9);
          if ((cVar5 == '\0') || (fVar36 = (float)FUN_140292610(lVar19), fVar36 < 1.0))
          goto LAB_1402b8026;
          local_1160 = local_348;
          uVar18 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             (local_348,"game/tiles_page14.rttex");
          uVar29 = FUN_1400a6e18();
          uVar18 = FUN_1400a5b5c(uVar29,local_128,uVar18);
          uVar29 = FUN_140008a6c();
          pbVar24 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                    FUN_14006970c(uVar29,uVar18,0);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_128);
          if (DAT_14050be90 < 110.755) {
            DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
          }
          uVar9 = FUN_140292ca0(lVar19);
          uVar18 = FUN_1400a20d8();
          lVar19 = FUN_140278860(uVar18,uVar9);
          uVar13 = *(uint *)(lVar19 + 200);
          local_fc0[0] = 0.0;
          local_fc0[1] = 0.0;
          lVar19 = FUN_1401b4b80();
          local_fb0 = *(float *)(lVar19 + 0x20);
          local_fac = *(undefined4 *)(lVar19 + 0x24);
          local_11b0 = local_fc0;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11d0 = &local_fb0;
          local_11c0 = (float)uVar13;
        }
        else {
          local_1160 = local_368;
          uVar18 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             (local_368,"game/tiles_page14.rttex");
          uVar29 = FUN_1400a6e18();
          uVar18 = FUN_1400a5b5c(uVar29,local_148,uVar18);
          uVar29 = FUN_140008a6c();
          pbVar24 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                    FUN_14006970c(uVar29,uVar18,0);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_148);
          uVar8 = FUN_140292ca0(param_6);
          uVar18 = FUN_1400a20d8();
          lVar19 = FUN_1402788a8(uVar18,uVar8 - 3);
          uVar13 = *(uint *)(lVar19 + 200);
          local_fe0[0] = 0.0;
          local_fe0[1] = 0.0;
          lVar19 = FUN_1401b4b80();
          local_fd0 = *(float *)(lVar19 + 0x20);
          local_fcc = *(undefined4 *)(lVar19 + 0x24);
          local_11b0 = local_fe0;
          local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
          local_11d0 = &local_fd0;
          local_11c0 = (float)uVar13;
        }
      }
      else {
        bVar6 = *(byte *)(param_6 + 2);
        DAT_14050be90 = DAT_14050be90 + 1.0;
        local_1160 = local_3a8;
        uVar18 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                 basic_string<char,std::char_traits<char>,std::allocator<char>_>
                           (local_3a8,"game/tiles_page14.rttex");
        uVar29 = FUN_1400a6e18();
        uVar18 = FUN_1400a5b5c(uVar29,local_168,uVar18);
        uVar29 = FUN_140008a6c();
        local_1160 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                     FUN_14006970c(uVar29,uVar18,0);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_168);
        if ((bVar6 >> 5 & 1) != 0) {
          DAT_14050be8c = DAT_14050be8c + 1;
        }
        if (((((*(byte *)(param_6 + 2) >> 6 & 1) != 0) && (*(byte *)((longlong)param_6 + 0xb) != 0))
            && (lVar19 = (longlong)
                         (int)((*(byte *)((longlong)param_6 + 0xb) - 1) *
                               *(int *)(*(longlong *)(lVar17 + 8) + 0x18) +
                              (uint)*(byte *)((longlong)param_6 + 10)) * 0x80 +
                         *(longlong *)(*(longlong *)(lVar17 + 8) + 0x28), lVar19 != 0)) &&
           (cVar5 = Tile_IsPlantedTree(), cVar5 != '\0')) {
          uVar8 = FUN_140292ca0(lVar19);
          uVar10 = FUN_140292ca0();
          if (uVar8 + 1 == (uint)uVar10) {
            uVar9 = FUN_140292ca0(lVar19);
            uVar18 = FUN_1400a20d8();
            lVar19 = FUN_140278860(uVar18,uVar9);
            local_1140 = *(uint *)(lVar19 + 200);
            FUN_140292610();
          }
        }
        local_1000[0] = 0.0;
        local_1000[1] = 0.0;
        lVar19 = FUN_1401b4b80();
        local_ff0 = *(float *)(lVar19 + 0x20);
        local_fec = *(undefined4 *)(lVar19 + 0x24);
        local_11b0 = local_1000;
        local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
        local_11c0 = (float)local_1140;
        local_11d0 = &local_ff0;
        pbVar24 = local_1160;
      }
      local_1190 = 0;
      local_1198 = (undefined *)0x0;
      local_11a0 = 0;
      local_11a8 = 0;
      local_11c8 = 0;
      local_11d8 = (float *)CONCAT44(local_11d8._4_4_,2);
      FUN_1400826b4(pbVar24);
LAB_1402b8026:
      if (((uint)piVar35[0x1d] >> 9 & 1) == 0) {
        return;
      }
      local_fa0 = *param_4;
      local_f9c = param_4[1];
      FUN_1402c02f8(lVar17,param_6,&local_fa0,param_5);
      return;
    }
    lVar19 = FUN_1401b4b80();
    fVar36 = *(float *)(lVar19 + 0x20);
    fVar31 = *param_4;
    DAT_14050be8c = DAT_14050be8c + 1;
    lVar19 = FUN_1401b4b80();
    local_d44 = *(float *)(lVar19 + 0x24) * 16.0 + param_4[1];
    local_d48 = fVar36 * 16.0 + fVar31;
    lVar19 = FUN_1401b4b80();
    local_d38 = *(float *)(lVar19 + 0x20);
    local_d34 = *(undefined4 *)(lVar19 + 0x24);
    uVar14 = (int)param_3 / *(int *)(lVar17 + 0x80);
    local_11a8 = (byte)local_1188;
    local_11b0 = &local_d48;
    local_11d0 = &local_d38;
LAB_1402b1344:
    local_11d8 = (float *)CONCAT44(local_11d8._4_4_,uVar14);
LAB_1402b134d:
    local_11b8 = (undefined ***)((ulonglong)local_11b8 & 0xffffffff00000000);
    local_1198 = &DAT_140409480;
    local_11c0 = (float)uVar13;
  }
LAB_1402b0958:
  local_11c8 = 1;
LAB_1402b07eb:
  local_1190 = 0;
  local_11a0 = 0;
  FUN_1400826b4(lVar17);
  return;
}

