void FUN_1400c50c4(longlong param_1,char param_2,char param_3,undefined8 param_4,char param_5)
{
  float fVar1;
  float fVar2;
  char cVar3;
  longlong *plVar4;
  bool bVar5;
  undefined1 uVar6;
  char cVar7;
  byte bVar8;
  char cVar9;
  char cVar10;
  short sVar11;
  ushort uVar12;
  undefined2 uVar13;
  int iVar14;
  longlong lVar15;
  undefined8 uVar16;
  longlong lVar17;
  int *piVar18;
  int *piVar19;
  ulonglong uVar20;
  float *pfVar21;
  char *pcVar22;
  int iVar23;
  longlong *plVar24;
  ulonglong uVar25;
  float fVar26;
  float fVar27;
  float fVar28;
  float fVar29;
  undefined4 uVar30;
  undefined4 uVar31;
  float fVar32;
  undefined4 uVar33;
  float fVar34;
  float fVar35;
  undefined8 local_res8;
  char local_res10;
  char local_res18;
  char local_res20;
  float *in_stack_fffffffffffffc78;
  undefined4 *puVar36;
  ulonglong in_stack_fffffffffffffc80;
  undefined4 *puVar37;
  uint uVar38;
  float in_stack_fffffffffffffc88;
  undefined4 uVar39;
  float local_354;
  float local_350 [2];
  undefined8 local_348;
  undefined8 local_340;
  undefined8 uStack_338;
  undefined4 local_330;
  undefined4 local_32c [3];
  undefined4 local_320;
  undefined4 local_31c;
  undefined1 local_310 [8];
  longlong *local_308;
  undefined4 local_300;
  undefined4 local_2fc;
  float local_2f0;
  undefined4 local_2ec;
  undefined4 local_2e0;
  undefined4 local_2dc;
  float local_2d0;
  undefined4 local_2cc;
  undefined4 local_2c0;
  undefined4 local_2bc;
  float local_2b0;
  undefined4 local_2ac;
  undefined4 local_2a0;
  undefined4 local_29c;
  undefined4 local_290;
  undefined4 local_28c;
  float local_280;
  float local_27c;
  float local_270;
  float local_26c;
  float local_260;
  float local_25c;
  float local_250;
  float local_24c;
  float local_240;
  float local_23c;
  float local_230;
  float local_22c;
  float local_220;
  float local_21c;
  float local_210;
  float local_20c;
  float local_200;
  float local_1fc;
  float local_1f0;
  float local_1ec;
  float local_1e0;
  float local_1dc;
  float local_1d0;
  float local_1cc;
  float local_1c0;
  float local_1bc;
  float local_1b0;
  float local_1ac;
  float local_1a0;
  undefined4 local_19c;
  float local_190;
  undefined4 local_18c;
  float local_180;
  undefined4 local_17c;
  undefined1 local_170 [16];
  undefined8 local_160;
  undefined8 local_158;
  undefined1 local_150 [8];
  undefined1 local_148 [8];
  undefined1 local_140 [8];
  undefined1 local_138 [8];
  undefined1 local_130 [8];
  undefined1 local_128 [8];
  undefined1 local_120 [8];
  undefined1 local_118 [8];
  undefined1 local_110 [8];
  undefined1 local_108 [200];
  local_res20 = (char)param_4;
  if ((*(uint *)(param_1 + 0x1228) >> 10 & 1) != 0) {
    return;
  }
  local_res10 = param_2;
  local_res18 = param_3;
  lVar15 = FUN_1400a6e70();
  if (lVar15 == 0) {
    return;
  }
  uVar16 = FUN_1400a6e70();
  lVar15 = FUN_1401a9618(uVar16);
  if (lVar15 == 0) {
    return;
  }
  lVar15 = FUN_1400a6e70();
  if (lVar15 == -0x1b0) {
    return;
  }
  lVar15 = FUN_1401b4b9c();
  if (lVar15 == 0) {
    return;
  }
  lVar15 = FUN_1401b4b9c();
  if (lVar15 == -200) {
    return;
  }
  lVar15 = FUN_1401b4b9c();
  lVar17 = FUN_1400a6e70();
  if (*(longlong *)(lVar17 + 0x128) == 0) {
    return;
  }
  lVar17 = FUN_1400a20d8();
  if (lVar17 == 0) {
    return;
  }
  if (*(longlong *)(param_1 + 0x15d0) == 0) {
    return;
  }
  uVar6 = 0;
  if (*(char *)(param_1 + 0x1266) != '\0') {
    return;
  }
  if (*(char *)(param_1 + 0x125e) != '\0') {
    return;
  }
  pfVar21 = (float *)(param_1 + 0x1240);
  fVar26 = *(float *)(param_1 + 0x1230);
  local_340 = *(undefined8 *)pfVar21;
  uStack_338 = *(undefined8 *)(param_1 + 0x1248);
  fVar27 = *(float *)(param_1 + 0x1234);
  local_350[0] = fVar26;
  local_res8._0_4_ = fVar27;
  if ((*(char *)(param_1 + 0x130d) == '\0') || (lVar17 = FUN_1400b91e0(param_1), lVar17 == 0)) {
    local_354 = uStack_338._4_4_;
    fVar28 = (float)uStack_338;
    fVar35 = (float)local_340;
  }
  else {
    fVar27 = *(float *)(param_1 + 0x124c);
    fVar28 = *(float *)(param_1 + 0x1244);
    fVar35 = *(float *)(param_1 + 0x124c);
    fVar32 = *(float *)(param_1 + 0x1244);
    fVar26 = floorf((*(float *)(param_1 + 0x1248) - *pfVar21) * 0.5 +
                    (float)(int)((*(float *)(param_1 + 0x1248) + *pfVar21) * 0.5 * 0.03125) * 32.0);
    fVar26 = (fVar26 + 10.0) - (float)((uint)*(byte *)(param_1 + 0x1265) << 3);
    local_350[0] = fVar26;
    fVar27 = floorf((float)(int)((fVar27 + fVar28) * 0.5 * 0.03125) * 32.0 + (fVar35 - fVar32) * 0.5
                   );
    fVar27 = (fVar27 - 2.0) + 10.0;
    local_res8._0_4_ = fVar27;
    sVar11 = FUN_140292ca0(lVar17);
    if (sVar11 == 0x28c) {
      DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
      if (*(char *)(param_1 + 0x1265) == '\0') {
        fVar26 = fVar26 + -6.0;
        local_350[0] = fVar26;
      }
      else {
        fVar26 = fVar26 + 6.0;
        local_350[0] = fVar26;
      }
    }
    else {
      sVar11 = FUN_140292ca0(lVar17);
      if (((sVar11 == 0xda) || (sVar11 = FUN_140292ca0(lVar17), sVar11 == 0x1160)) ||
         (sVar11 = FUN_140292ca0(lVar17), sVar11 == 0x1e3a)) {
        fVar27 = fVar27 + 1.0;
        local_res8._0_4_ = fVar27;
      }
      else {
        sVar11 = FUN_140292ca0(lVar17);
        if (sVar11 == 0x18b4) {
          fVar27 = fVar27 + 6.0;
          local_res8._0_4_ = fVar27;
        }
        else {
          sVar11 = FUN_140292ca0(lVar17);
          if (((sVar11 == 0x1142) || (sVar11 = FUN_140292ca0(lVar17), sVar11 == 0x1812)) ||
             ((sVar11 = FUN_140292ca0(lVar17), sVar11 == 0x1814 ||
              (sVar11 = FUN_140292ca0(lVar17), sVar11 == 0x183e)))) {
            fVar27 = fVar27 + 2.0;
            local_res8._0_4_ = fVar27;
          }
        }
      }
    }
    fVar32 = fVar27 - *(float *)(param_1 + 0x1234);
    fVar28 = fVar26 - *(float *)(param_1 + 0x1230);
    fVar35 = (float)local_340 + fVar28;
    fVar28 = (float)uStack_338 + fVar28;
    local_354 = uStack_338._4_4_ + fVar32;
    local_340 = CONCAT44(local_340._4_4_ + fVar32,fVar35);
    uStack_338 = CONCAT44(local_354,fVar28);
  }
  if (((0.0 < *(float *)(param_1 + 0x1348)) || (0.0 < *(float *)(param_1 + 0x1344))) &&
     (param_3 != '\0')) {
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    if (*(char *)(param_1 + 0x1265) == '\0') {
      fVar32 = (float)FUN_14008c478();
    }
    else {
      fVar32 = (float)FUN_14008c478();
    }
    if (360.0 <= fVar32) {
      fVar32 = fVar32 + -360.0;
    }
    lVar17 = FUN_1402461bc(*(undefined8 *)(param_1 + 0x15d0));
    uVar33 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    uVar30 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if ((*(char *)(param_1 + 0x130d) != '\0') && (lVar17 != 0)) {
      bVar8 = *(byte *)(lVar17 + 8);
      DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
      uVar12 = FUN_140292ca0(lVar17);
      in_stack_fffffffffffffc80 = CONCAT44(uVar30,(uint)uVar12);
      uVar16 = CONCAT71((int7)((ulonglong)in_stack_fffffffffffffc78 >> 8),1);
      FUN_1400d59c4(local_310,pfVar21,param_1 + 0x132c,
                    CONCAT71((int7)((ulonglong)param_4 >> 8),bVar8 >> 5) & 0xffffffffffffff01,uVar16
                    ,in_stack_fffffffffffffc80,0x41200000,0x41000000,0x40000000,0x41200000);
      uVar33 = (undefined4)((ulonglong)uVar16 >> 0x20);
      DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a878 + (int)DAT_14040a870);
    }
    if ((*(short *)(param_1 + 0x12) == 0x6f4) && ((*(byte *)(param_1 + 0x1226) & 1) == 0)) {
      DAT_14040a874 = DAT_14040a874 + (int)DAT_14040a878 * -2 + DAT_14040a870 * -2;
    }
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc88 = 0.0;
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar33,fVar32);
    FUN_14019a410(lVar17 + 200,0xdb);
    param_2 = local_res10;
  }
  if (*(short *)(param_1 + 0x18) == 0x10a4) {
    uVar16 = FUN_1401b4b9c();
    FUN_1402a9798(uVar16);
    if (param_2 == '\0') {
      return;
    }
    lVar15 = FUN_1401b4b9c();
    FUN_14008c478();
    FUN_14008c478();
    FUN_14019a410(lVar15 + 200,0x75);
    return;
  }
  if (*(short *)(param_1 + 0x1e) == 0x2072) {
    fVar32 = *(float *)(param_1 + 0x1338) * 16.0 + fVar27;
    fVar34 = (float)(int)((-(uint)(*(char *)(param_1 + 0x1265) != '\0') & 2) - 1) *
             *(float *)(param_1 + 0x1334) * 16.0 + fVar26;
    if (DAT_14040a878 < 114.052) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    iVar23 = -2;
    do {
      iVar14 = FUN_1402d3d58();
      if (iVar14 == (iVar14 / 0x3c) * 0x3c) {
        lVar17 = FUN_1401b4b9c();
        in_stack_fffffffffffffc88 = (float)(*(char *)(param_1 + 0x1265) != '\0');
        in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
        in_stack_fffffffffffffc78 =
             (float *)CONCAT44((int)((ulonglong)in_stack_fffffffffffffc78 >> 0x20),0x43340000);
        FUN_14019a410(lVar17 + 200,0x11a,
                      fVar34 - (float)(int)(((-(uint)(*(char *)(param_1 + 0x1265) != '\0') & 2) - 1)
                                           * iVar23) * *(float *)(param_1 + 0x1334),
                      fVar32 - *(float *)(param_1 + 0x1338) * 50.0,in_stack_fffffffffffffc78,
                      in_stack_fffffffffffffc80,in_stack_fffffffffffffc88,0);
      }
      iVar23 = iVar23 + 4;
    } while (iVar23 < 0x1e);
    iVar23 = FUN_1402d3d58();
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if (iVar23 == (iVar23 / 0x96) * 0x96) {
      lVar17 = FUN_1401b4b9c();
      in_stack_fffffffffffffc88 = (float)(*(char *)(param_1 + 0x1265) != '\0');
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
      in_stack_fffffffffffffc78 =
           (float *)CONCAT44((int)((ulonglong)in_stack_fffffffffffffc78 >> 0x20),0x43340000);
      FUN_14019a410(lVar17 + 200,0x11a,*(float *)(param_1 + 0x1334) * 15.0 + fVar34,
                    fVar32 - *(float *)(param_1 + 0x1338) * 52.0,in_stack_fffffffffffffc78,
                    in_stack_fffffffffffffc80,in_stack_fffffffffffffc88,0);
    }
    iVar23 = FUN_1402d3d58();
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if (iVar23 == (iVar23 / 0x96) * 0x96) {
      lVar17 = FUN_1401b4b9c();
      in_stack_fffffffffffffc88 = (float)(*(char *)(param_1 + 0x1265) != '\0');
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x40000000);
      in_stack_fffffffffffffc78 =
           (float *)CONCAT44((int)((ulonglong)in_stack_fffffffffffffc78 >> 0x20),0x43340000);
      FUN_14019a410(lVar17 + 200,0x11a,*(float *)(param_1 + 0x1334) * 5.0 + fVar34,
                    fVar32 - *(float *)(param_1 + 0x1338) * 52.0,in_stack_fffffffffffffc78,
                    in_stack_fffffffffffffc80,in_stack_fffffffffffffc88,0);
    }
  }
  if (*(short *)(param_1 + 0x1e) == 0x1778) {
    DAT_14040a878 = DAT_14040a878 + 222066.0;
    if ((*(char *)(param_1 + 0xca0) == '\0') || (*(int *)(param_1 + 0xd00) != 0x3b)) {
      local_23c = *(float *)(param_1 + 0x1254) + *(float *)(param_1 + 0x1234);
      local_240 = *(float *)(param_1 + 0x1250) + *(float *)(param_1 + 0x1230);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffffffffff00);
      FUN_140197940((char *)(param_1 + 0xca0),0x3b,&local_240,0,in_stack_fffffffffffffc78);
      DAT_14040a878 = DAT_14040a878 + 58471.3;
      *(undefined4 *)(param_1 + 0xce0) = 0x3f800000;
      *(undefined8 *)(param_1 + 0xce4) = 0x3f800000;
    }
    if (*(char *)(param_1 + 0x1265) == '\0') {
      uVar33 = 0;
    }
    else {
      uVar33 = 0x43340000;
    }
    *(undefined4 *)(param_1 + 0xcb4) = uVar33;
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  }
  else if ((*(int *)(param_1 + 0xd00) == 0x3b) && ((*(uint *)(param_1 + 0x1228) & 0x1c0) == 0)) {
    *(undefined1 *)(param_1 + 0xca0) = 0;
    *(undefined4 *)(param_1 + 0xd00) = 0;
    *(undefined4 *)(param_1 + 0xd08) = 0;
    FUN_14019951c();
  }
  if (*(short *)(param_1 + 0x16) == 0x20a4) {
    if ((*(char *)(param_1 + 0x580) == '\0') || (*(int *)(param_1 + 0x5e0) != 0xe5)) {
      local_22c = *(float *)(param_1 + 0x1254) + *(float *)(param_1 + 0x1234);
      local_230 = *(float *)(param_1 + 0x1230) + *(float *)(param_1 + 0x1250);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffffffffff00);
      FUN_140197940((char *)(param_1 + 0x580),0xe5,&local_230,0,in_stack_fffffffffffffc78);
      DAT_14040a878 = DAT_14040a878 + 129698.0;
      *(undefined4 *)(param_1 + 0x5c0) = 0x3f800000;
      *(undefined8 *)(param_1 + 0x5c4) = 0x3f800000;
    }
    if (*(char *)(param_1 + 0x1265) == '\0') {
      uVar33 = 0;
    }
    else {
      uVar33 = 0x43340000;
    }
    *(undefined4 *)(param_1 + 0x594) = uVar33;
    DAT_14040a878 = DAT_14040a878 + 216427.0;
  }
  else if (*(int *)(param_1 + 0x5e0) == 0xe5) {
    *(undefined1 *)(param_1 + 0x580) = 0;
    *(undefined4 *)(param_1 + 0x5e0) = 0;
    *(undefined4 *)(param_1 + 0x5e8) = 0;
    FUN_14019951c();
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if (*(short *)(param_1 + 0x1a) == 0x1cb6) {
    DAT_14040a878 = DAT_14040a878 + 4.0;
    fVar32 = *(float *)(param_1 + 0x1230);
    fVar34 = *(float *)(param_1 + 0x1234);
    fVar1 = *(float *)(param_1 + 0x1250);
    fVar2 = *(float *)(param_1 + 0x1254);
    fVar29 = (float)FUN_14008c478();
    fVar29 = fVar32 + fVar1 + fVar29;
    fVar32 = (float)FUN_14008c478();
    fVar32 = fVar34 + fVar2 + fVar32;
    if ((*(float *)(param_1 + 0x1238) != 0.0) || (*(char *)(param_1 + 0x125f) == '\0')) {
      uVar6 = 1;
    }
    in_stack_fffffffffffffc78 = &local_260;
    in_stack_fffffffffffffc88 = (float)((uint)in_stack_fffffffffffffc88 & 0xffffff00);
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3c23d70a);
    local_260 = fVar29;
    local_25c = fVar32;
    FUN_1400cdf00(param_1,5,0x1cb6,0x87,in_stack_fffffffffffffc78,in_stack_fffffffffffffc80,
                  in_stack_fffffffffffffc88,1,uVar6);
    if ((*(char *)(param_1 + 0x125f) == '\0') && (iVar23 = FUN_14008c41c(9), iVar23 == 0)) {
      local_210 = fVar29;
      local_20c = fVar32;
      lVar17 = FUN_1401b4b9c();
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffffffffff00);
      FUN_14019c228(lVar17 + 200,0x87,&local_210,0x3c23d70a,in_stack_fffffffffffffc78);
    }
  }
  if (*(short *)(param_1 + 0x1c) == 0x1cf4) {
    local_1fc = *(float *)(param_1 + 0x1254) + *(float *)(param_1 + 0x1234);
    if (*(char *)(param_1 + 0x1265) == '\0') {
      local_200 = 6.0;
    }
    else {
      local_200 = -6.0;
    }
    local_200 = (*(float *)(param_1 + 0x1250) + *(float *)(param_1 + 0x1230)) - local_200;
    if ((*(float *)(param_1 + 0x1238) != 0.0) || (uVar6 = 0, *(char *)(param_1 + 0x125f) == '\0')) {
      uVar6 = 1;
    }
    in_stack_fffffffffffffc78 = &local_200;
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    FUN_1400cdf00(param_1,6,0x1cf4,0xa0,in_stack_fffffffffffffc78,in_stack_fffffffffffffc80,
                  (uint)in_stack_fffffffffffffc88 & 0xffffff00,1,uVar6);
  }
  FUN_1400ce138(param_1);
  FUN_1400ce030(param_1);
  FUN_1400ce634(param_1);
  FUN_1400ce840(param_1);
  FUN_1400ce97c(param_1);
  FUN_1400cea10(param_1);
  FUN_1400ceaf0(param_1);
  if (DAT_14040a878 < 79.2165) {
    DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
  }
  FUN_1400cf408(param_1);
  DAT_14040a874 = DAT_14040a874 + 0x28;
  FUN_1400cebc8(param_1);
  FUN_1400cf200(param_1);
  FUN_1400cf304(param_1);
  DAT_14040a878 = DAT_14040a878 + 2.0;
  FUN_1400d5074(param_1);
  FUN_1400d53b4(param_1);
  if (DAT_14040a878 < 98.9969) {
    DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
  }
  FUN_1400ced6c(param_1,param_3);
  if ((((*(short *)(param_1 + 0x20) == 0x974) && (param_3 != '\0')) &&
      (iVar23 = FUN_14008c41c(2), iVar23 != 0)) && (*(longlong *)(param_1 + 0x15d0) != 0)) {
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar17 + 200,0x7e);
  }
  iVar23 = 0x21;
  if (((*(char *)(param_1 + 0x1261) != '\0') && (local_res20 != '\0')) &&
     ((*(short *)(param_1 + 0x18) != 0x120 && (*(short *)(param_1 + 0x1e) != 0x5ee)))) {
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    floorf(local_340._4_4_);
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar17 + 200,0x21);
  }
  if (param_3 != '\0') {
    uVar16 = FUN_1400a6e70();
    lVar17 = FUN_1401a9618(uVar16);
    if (*(longlong *)(param_1 + 0x15d0) == lVar17) {
      lVar17 = FUN_1400a6e70();
      cVar7 = FUN_140289f28(lVar17 + 0x1b0);
      if (cVar7 != '\0') {
        DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
        bVar8 = *(byte *)(param_1 + 0x1265);
        fVar32 = (fVar27 - 27.0) + *(float *)(param_1 + 0x1340);
        fVar27 = *(float *)(param_1 + 0x133c);
        lVar17 = FUN_1401b4b9c();
        in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
        uVar20 = (ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000;
        FUN_14019a410(lVar17 + 200,0xa9,
                      ((float)(int)((uint)bVar8 * -2 + 1) * fVar27 + fVar26 + 2.0) -
                      (float)((uint)*(byte *)(param_1 + 0x1265) << 2),fVar32,uVar20,
                      in_stack_fffffffffffffc80,0,0);
        lVar17 = FUN_1401b4b9c();
        in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
        in_stack_fffffffffffffc78 = (float *)(uVar20 & 0xffffffff00000000);
        FUN_14019a410(lVar17 + 200,0xa9,
                      ((uint)*(byte *)(param_1 + 0x1265) + (uint)*(byte *)(param_1 + 0x1265) * 4) *
                      4,fVar32,in_stack_fffffffffffffc78,in_stack_fffffffffffffc80,0,0);
      }
    }
  }
  if (((*(uint *)(param_1 + 0x1224) >> 0xf & 1) != 0) && (param_2 != '\0')) {
    FUN_14008c478();
    FUN_14008c478();
    DAT_14040a878 = DAT_14040a878 + 223087.0;
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar17 + 200,0x12);
  }
  if (((*(uint *)(param_1 + 0x1224) >> 0xe & 1) != 0) && (param_2 != '\0')) {
    FUN_14008c478();
    FUN_14008c478();
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar17 + 200,0xe);
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if (((*(byte *)(param_1 + 0x1226) & 1) == 0) || (param_2 == '\0')) {
    fVar26 = local_340._4_4_;
  }
  else {
    FUN_14008c478();
    fVar26 = local_340._4_4_;
    FUN_14008c478();
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar17 + 200,0x1a);
    if (DAT_14040a878 < 4.17628) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
  }
  if (*(int *)(param_1 + 0x15e8) == 0) {
    if (*(char *)(param_1 + 0x1269) != '\0') {
      *(undefined1 *)(param_1 + 0x1f0) = 0;
      *(undefined4 *)(param_1 + 0x250) = 0;
      *(undefined4 *)(param_1 + 600) = 0;
      FUN_14019951c();
      *(undefined1 *)(param_1 + 0x1269) = 0;
    }
  }
  else {
    if (*(char *)(param_1 + 0x1269) == '\0') {
      local_1ec = *(float *)(param_1 + 0x1254) + *(float *)(param_1 + 0x1234);
      local_1f0 = *(float *)(param_1 + 0x1250) + *(float *)(param_1 + 0x1230);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffffffffff00);
      FUN_140197940(param_1 + 0x1f0,6,&local_1f0,0,in_stack_fffffffffffffc78);
      *(undefined1 *)(param_1 + 0x1269) = 1;
      DAT_14040a878 = DAT_14040a878 + 92267.4;
    }
    iVar14 = *(int *)(param_1 + 0x15e4);
    if (iVar14 == 1) {
      if (DAT_14040a878 < 111.896) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
      *(undefined8 *)(param_1 + 0x230) = 0x3f800000;
      *(undefined4 *)(param_1 + 0x238) = 0;
    }
    else if (iVar14 == 2) {
      *(undefined4 *)(param_1 + 0x230) = 0;
      *(undefined8 *)(param_1 + 0x234) = 0x3f800000;
      DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    }
    else if (iVar14 == 3) {
      *(undefined8 *)(param_1 + 0x230) = 0;
      *(undefined4 *)(param_1 + 0x238) = 0x3f800000;
    }
  }
  if (((*(short *)(param_1 + 0x16) != 0x1354) ||
      (fVar27 = (float)FUN_14000ebec(param_1 + 0x1238), fVar27 <= 0.0)) ||
     (bVar8 = FUN_1400b8f08(param_1), (bVar8 & 1) != 0)) {
    if (*(int *)(param_1 + 0x5e0) == 10) {
      *(undefined1 *)(param_1 + 0x580) = 0;
      *(undefined4 *)(param_1 + 0x5e0) = 0;
      *(undefined4 *)(param_1 + 0x5e8) = 0;
      FUN_14019951c();
    }
  }
  else {
    if (*(char *)(param_1 + 0x580) == '\0') {
      local_1dc = *(float *)(param_1 + 0x1254) + *(float *)(param_1 + 0x1234);
      local_1e0 = *(float *)(param_1 + 0x1230) + *(float *)(param_1 + 0x1250);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffffffffff00);
      FUN_140197940((char *)(param_1 + 0x580),10,&local_1e0,0,in_stack_fffffffffffffc78);
    }
    if (*(char *)(param_1 + 0x1265) == '\0') {
      *(undefined4 *)(param_1 + 0x594) = 0x43870000;
      *(undefined4 *)(param_1 + 0x58c) = 0xc1500000;
      *(undefined4 *)(param_1 + 0x590) = 0xc0a00000;
    }
    else {
      *(undefined4 *)(param_1 + 0x594) = 0x42b40000;
      *(undefined4 *)(param_1 + 0x58c) = 0x41500000;
      *(undefined4 *)(param_1 + 0x590) = 0xc0a00000;
      DAT_14040a878 = DAT_14040a878 + 276029.0;
    }
  }
  if (((*(short *)(param_1 + 0x12) != 0x1490) ||
      (fVar27 = (float)FUN_14000ebec(param_1 + 0x1238), fVar27 <= 0.0)) ||
     ((*(byte *)(param_1 + 0x1226) & 1) != 0)) {
    if (*(int *)(param_1 + 0x250) == 0x27) {
      *(undefined1 *)(param_1 + 0x1f0) = 0;
      *(undefined4 *)(param_1 + 0x250) = 0;
      *(undefined4 *)(param_1 + 600) = 0;
      FUN_14019951c();
    }
  }
  else if (*(char *)(param_1 + 0x1f0) == '\0') {
    local_1cc = *(float *)(param_1 + 0x1254) + *(float *)(param_1 + 0x1234);
    local_1d0 = *(float *)(param_1 + 0x1250) + *(float *)(param_1 + 0x1230);
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffffffffff00)
    ;
    FUN_140197940((char *)(param_1 + 0x1f0),0x27,&local_1d0,0,in_stack_fffffffffffffc78);
  }
  if (((*(short *)(param_1 + 0x16) == 0x152a) && (*(char *)(param_1 + 0x125f) != '\0')) &&
     (*(float *)(param_1 + 0x1238) != 0.0)) {
    lVar17 = FUN_140246228(*(undefined8 *)(param_1 + 0x15d0));
    uVar12 = *(ushort *)(lVar17 + 4);
    lVar17 = FUN_1400a20d8();
    if (*(int *)((ulonglong)uVar12 * 0x378 + *(longlong *)(lVar17 + 8) + 4) != 0x1d) {
      uVar16 = FUN_140246228(*(undefined8 *)(param_1 + 0x15d0));
      sVar11 = FUN_140292ca0(uVar16);
      if (sVar11 != 0x15e2) goto LAB_1400c698e;
    }
    if ((*(char *)(param_1 + 0x580) == '\0') || (*(int *)(param_1 + 0x5e0) != 0x30)) {
      local_21c = *(float *)(param_1 + 0x1254) + *(float *)(param_1 + 0x1234);
      local_220 = *(float *)(param_1 + 0x1230) + *(float *)(param_1 + 0x1250);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffffffffff00);
      FUN_140197940((char *)(param_1 + 0x580),0x30,&local_220,0,in_stack_fffffffffffffc78);
    }
    piVar18 = (int *)FUN_140246228(*(undefined8 *)(param_1 + 0x15d0));
    DAT_14040a874 = DAT_14040a874 + 1;
    uVar12 = FUN_140292ca0(piVar18);
    uVar16 = FUN_1400a20d8();
    lVar17 = FUN_140278860(uVar16,uVar12 + 1);
    uVar13 = FUN_140292ca0(piVar18);
    uVar16 = FUN_1400a20d8();
    piVar19 = (int *)FUN_140278860(uVar16,uVar13);
    cVar7 = local_res18;
    if ((lVar17 != 0) && (piVar19 != (int *)0x0)) {
      FUN_140246228(*(undefined8 *)(param_1 + 0x15d0));
      DAT_14040a878 = DAT_14040a878 + 89860.1;
      uVar20 = (ulonglong)*(uint *)(lVar17 + 0xc4);
      if (DAT_14040a878 < 150.218) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
      if (*piVar19 == 0x1516) {
        if (*piVar18 == 0) {
          uVar16 = FUN_1400a20d8();
          lVar17 = FUN_1402788a8(uVar16,0x155f);
          uVar20 = (ulonglong)*(uint *)(lVar17 + 0xc4);
        }
        if (*piVar18 == 1) {
          uVar16 = FUN_1400a20d8();
          lVar17 = FUN_1402788a8(uVar16,0x1561);
          uVar20 = (ulonglong)*(uint *)(lVar17 + 0xc4);
        }
        if (*piVar18 == 2) {
          uVar16 = FUN_1400a20d8();
          lVar17 = FUN_1402788a8(uVar16,0x1563);
          uVar20 = (ulonglong)*(uint *)(lVar17 + 0xc4);
        }
        if (*piVar18 == 3) {
          uVar16 = FUN_1400a20d8();
          lVar17 = FUN_1402788a8(uVar16,0x1565);
          uVar20 = (ulonglong)*(uint *)(lVar17 + 0xc4);
        }
        if (*piVar18 == 4) {
          uVar16 = FUN_1400a20d8();
          lVar17 = FUN_1402788a8(uVar16,0x1567);
          uVar20 = (ulonglong)*(uint *)(lVar17 + 0xc4);
        }
      }
      *(float *)(param_1 + 0x5c0) = (float)(uVar20 >> 8 & 0xff) / 255.0;
      *(float *)(param_1 + 0x5c4) = (float)(uVar20 >> 0x10 & 0xff) / 255.0;
      *(float *)(param_1 + 0x5c8) = (float)(uVar20 >> 0x18) / 255.0;
      *(undefined4 *)(param_1 + 0x594) = 0;
      cVar7 = local_res18;
      if (*(char *)(param_1 + 0x1265) != '\0') {
        *(undefined4 *)(param_1 + 0x594) = 0x43340000;
      }
    }
  }
  else {
LAB_1400c698e:
    cVar7 = param_3;
    if (*(int *)(param_1 + 0x5e0) == 0x30) {
      DAT_14040a878 = DAT_14040a878 + 106037.0;
      *(undefined1 *)(param_1 + 0x580) = 0;
      *(undefined4 *)(param_1 + 0x5e0) = 0;
      *(undefined4 *)(param_1 + 0x5e8) = 0;
      FUN_14019951c();
      cVar7 = param_3;
    }
  }
  FUN_1400ce47c(param_1);
  FUN_1400ce2ec(param_1);
  DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  if ((*(short *)(param_1 + 0x10) == 0x9b6) && (cVar7 != '\0')) {
    iVar14 = FUN_14008c41c(3);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if (iVar14 != 0) {
      DAT_14040a874 = DAT_14040a874 + 1;
      fVar27 = *(float *)(param_1 + 0x1330);
      lVar17 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x41200000);
      in_stack_fffffffffffffc78 =
           (float *)CONCAT44((int)((ulonglong)in_stack_fffffffffffffc78 >> 0x20),0x43870000);
      FUN_14019a410(lVar17 + 200,0x57,(fVar35 + fVar28) * 0.5,
                    (local_354 + fVar26) * 0.5 - fVar27 * 32.0,in_stack_fffffffffffffc78,
                    in_stack_fffffffffffffc80,0,0);
      DAT_14040a878 = DAT_14040a878 + 273828.0;
    }
  }
  if (((*(short *)(param_1 + 0x10) == 0x1212) && (cVar7 != '\0')) &&
     (iVar14 = FUN_14008c41c(4), iVar14 == 0)) {
    FUN_14008c478();
    FUN_14008c478();
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar17 + 200,0xdf);
  }
  if (((*(short *)(param_1 + 0x16) == 0xe70) && (cVar7 != '\0')) &&
     ((iVar14 = FUN_14008c41c(3), iVar14 != 0 && (*(char *)(param_1 + 0x1267) == '\0')))) {
    uVar20 = FUN_1400b8f08(param_1);
    uVar38 = (uint)(in_stack_fffffffffffffc80 >> 0x20);
    if ((uVar20 & 1) == 0) {
      FUN_14008c478();
      uVar33 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
      FUN_14008c478();
      lVar17 = FUN_1401b4b9c();
      FUN_14008c478();
      in_stack_fffffffffffffc80 = (ulonglong)uVar38 << 0x20;
      in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar33,0x43870000);
      FUN_14019a410(lVar17 + 200,0x57);
    }
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if ((*(short *)(param_1 + 0x1a) == 0x992) && (local_res10 != '\0')) {
    FUN_140259374(param_1 + 0x1360,local_150);
    FUN_14008c444(0xfffffff6,10);
    FUN_140259374(param_1 + 0x1360,local_148);
    FUN_14008c444(0xfffffff6,10);
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar17 + 200,0x4e);
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if ((*(short *)(param_1 + 0x1a) == 0x1d96) && (local_res10 != '\0')) {
    FUN_140259374(param_1 + 0x1360,local_140);
    FUN_14008c444(0xfffffff6,10);
    FUN_140259374(param_1 + 0x1360,local_138);
    FUN_14008c444(0xfffffff6,10);
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar17 + 200,0x12);
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if ((*(short *)(param_1 + 0x1a) == 0x1e50) && (local_res10 != '\0')) {
    FUN_140259374(param_1 + 0x1360,local_130);
    FUN_14008c444(0xfffffff6,10);
    FUN_140259374(param_1 + 0x1360,local_128);
    FUN_14008c444(0xfffffff6,10);
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar17 + 200,0x6b);
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if ((*(short *)(param_1 + 0x1a) == 0x1f3e) && (local_res10 != '\0')) {
    FUN_140259374(param_1 + 0x1360,local_120);
    FUN_14008c444(0xfffffff6,10);
    FUN_140259374(param_1 + 0x1360,local_118);
    FUN_14008c444(0xfffffff6,10);
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar17 + 200,0x66);
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if ((*(short *)(param_1 + 0x1a) == 0x1e46) && (local_res10 != '\0')) {
    FUN_140259374(param_1 + 0x1360,local_110);
    FUN_14008c444(0,0);
    DAT_14040a878 = DAT_14040a878 + 4.0;
    FUN_140259374(param_1 + 0x1360,local_108);
    FUN_14008c444(0,0);
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f000000);
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar17 + 200,0x62);
  }
  cVar3 = local_res10;
  if (((*(short *)(param_1 + 0x1a) == 0x1de2) && (local_res10 != '\0')) &&
     (iVar14 = FUN_14008c41c(3), iVar14 == 0)) {
    uVar20 = CONCAT44((int)((ulonglong)in_stack_fffffffffffffc78 >> 0x20),0x41200000);
    FUN_1400ad008(param_1,&local_348,param_1 + 0x132c,0x41200000,uVar20);
    iVar14 = FUN_14008c444(0xfffffff6,10);
    fVar27 = (float)local_348 + (float)iVar14;
    iVar14 = FUN_14008c444(0xfffffff6,10);
    local_1bc = local_348._4_4_ + (float)iVar14;
    local_1c0 = fVar27;
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc78 = (float *)(uVar20 & 0xffffffffffffff00);
    FUN_14019c228(lVar17 + 200,0xb0,&local_1c0,0,in_stack_fffffffffffffc78);
    local_160 = 0;
    local_158 = 0xf;
    local_170[0] = 0;
    FUN_140004e60(local_170,"audio/spark.wav");
    FUN_1402448a4(*(undefined8 *)(param_1 + 0x15d0),local_170);
    DAT_14040a874 = DAT_14040a874 + 7;
  }
  if (*(short *)(param_1 + 0x1c) == 0xdb8) {
    DAT_14040a878 = DAT_14040a878 + 168974.0;
    FUN_14008c478();
    FUN_14008c478((local_354 + fVar26) * 0.5);
    DAT_14040a878 = DAT_14040a878 + 1.0;
    cVar9 = FUN_1400d5f0c(param_1,1);
    if ((cVar9 == '\0') || (cVar7 == '\0')) {
      if (cVar3 == '\0') goto LAB_1400c721e;
      lVar17 = FUN_1401b4b9c();
      uVar33 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    }
    else {
      lVar17 = FUN_1401b4b9c();
      uVar33 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    }
    uVar30 = FUN_14008c478();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar33,uVar30);
    FUN_14019a410(lVar17 + 200,0x35);
  }
LAB_1400c721e:
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if (((*(short *)(param_1 + 0x1c) == 0xc48) || (*(short *)(param_1 + 0x1c) == 0x1d4e)) &&
     (cVar3 != '\0')) {
    FUN_14008c478();
    FUN_14008c478((local_354 + local_340._4_4_) * 0.5);
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar17 + 200,0x66);
  }
  if ((((cVar7 != '\0') && (*(longlong *)(param_1 + 0x15d0) != 0)) &&
      (lVar17 = FUN_1400a6e70(), *(longlong *)(lVar17 + 0x128) != 0)) &&
     ((lVar17 = FUN_1400a6e70(), *(longlong *)(*(longlong *)(lVar17 + 0x128) + 0x138) != 0 &&
      (lVar17 = FUN_1400a6e70(),
      *(longlong *)(*(longlong *)(*(longlong *)(lVar17 + 0x128) + 0x138) + 0x28) != 0)))) {
    lVar17 = FUN_1400a6e70();
    sVar11 = FUN_140292ca0(*(undefined8 *)(*(longlong *)(lVar17 + 0x128) + 0x138));
    if ((sVar11 == 0x12c2) &&
       ((lVar17 = FUN_1400a6e70(),
        0x7f < *(byte *)(*(longlong *)(*(longlong *)(*(longlong *)(lVar17 + 0x128) + 0x138) + 0x28)
                        + 9) &&
        (lVar17 = FUN_1400a6e70(),
        *(int *)(*(longlong *)(*(longlong *)(*(longlong *)(lVar17 + 0x128) + 0x138) + 0x28) + 0xc)
        == *(int *)(*(longlong *)(param_1 + 0x15d0) + 0x1e4))))) {
      lVar17 = FUN_1401b4b9c();
      for (fVar26 = *(float *)(lVar17 + 0x1968) * 4.0; 360.0 <= fVar26; fVar26 = fVar26 + -360.0) {
      }
      puVar37 = &local_330;
      puVar36 = local_32c;
      FUN_1402c1094();
      lVar17 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = (ulonglong)puVar37 & 0xffffffff00000000;
      in_stack_fffffffffffffc78 = (float *)((ulonglong)puVar36 & 0xffffffff00000000);
      FUN_14019a410(lVar17 + 200,0xea);
    }
  }
  if ((((*(uint *)(param_1 + 0x1224) >> 0x12 & 1) != 0) && (cVar3 != '\0')) &&
     (*(longlong *)(param_1 + 0x15d0) != 0)) {
    lVar17 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar17 + 200,0x6f);
  }
  if (((*(short *)(param_1 + 0x12) == 0x2128) && ((*(byte *)(param_1 + 0x1226) & 1) == 0)) &&
     ((cVar3 != '\0' && ((*(longlong *)(param_1 + 0x15d0) != 0 && (DAT_14040a87c == 0)))))) {
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200,0x12e);
  }
  uVar30 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  uVar33 = 0;
  if (((*(uint *)(param_1 + 0x1224) >> 0x11 & 1) != 0) && (cVar7 != '\0')) {
    FUN_14008c478();
    FUN_14008c478();
    DAT_14040a878 = DAT_14040a878 + 213176.0;
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar30,0x3f800000);
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200,2);
  }
  if (((*(short *)(param_1 + 0x1a) == 0x754) ||
      (((*(short *)(param_1 + 0x14) == 0x1352 || (*(short *)(param_1 + 0x16) == 0x18e4)) &&
       ((*(byte *)(param_1 + 0x1226) & 1) == 0)))) &&
     ((cVar7 != '\0' && (uVar20 = FUN_1400b8f08(param_1), (uVar20 & 2) == 0)))) {
    FUN_14008c478(fVar35 - 4.0,fVar28 + 4.0);
    DAT_14040a874 = DAT_14040a874 + 1;
    if (*(longlong *)(param_1 + 0x15d0) != 0) {
      uVar33 = *(undefined4 *)(*(longlong *)(param_1 + 0x15d0) + 0x48);
    }
    lVar15 = FUN_1400b91e0(param_1);
    if (lVar15 == 0) {
LAB_1400c770e:
      bVar5 = false;
    }
    else {
      uVar16 = FUN_1400b91e0(param_1);
      sVar11 = FUN_140292ca0(uVar16);
      if (sVar11 == 0x118) goto LAB_1400c770e;
      uVar16 = FUN_1400b91e0(param_1);
      sVar11 = FUN_140292ca0(uVar16);
      if (sVar11 == 0x4e8) goto LAB_1400c770e;
      uVar16 = FUN_1400b91e0(param_1);
      sVar11 = FUN_140292ca0(uVar16);
      if (sVar11 == 0x1810) goto LAB_1400c770e;
      uVar16 = FUN_1400b91e0(param_1);
      sVar11 = FUN_140292ca0(uVar16);
      bVar5 = true;
      if (sVar11 == 0x191a) goto LAB_1400c770e;
    }
    if ((((*(short *)(param_1 + 0x16) == 0x18e4) && (*(char *)(param_1 + 0x130d) == '\0')) &&
        ((*(byte *)(param_1 + 0x1226) & 1) == 0)) &&
       ((*(char *)(param_1 + 0x1294) != '\t' || (bVar5)))) {
      in_stack_fffffffffffffc80 =
           CONCAT71((int7)(in_stack_fffffffffffffc80 >> 8),*(undefined1 *)(param_1 + 0x1265));
      in_stack_fffffffffffffc78 =
           (float *)CONCAT44((int)((ulonglong)in_stack_fffffffffffffc78 >> 0x20),uVar33);
      FUN_1400d085c(param_1,&local_340,param_1 + 0x133c,param_1 + 0x580,in_stack_fffffffffffffc78,
                    in_stack_fffffffffffffc80,*(undefined1 *)(param_1 + 0x125f),
                    *(undefined1 *)(param_1 + 0x1264),*(undefined4 *)(param_1 + 0x1318));
    }
    else if (((*(short *)(param_1 + 0x14) == 0x1352) &&
             ((*(char *)(param_1 + 0x130d) == '\0' && ((*(byte *)(param_1 + 0x1226) & 1) == 0)))) &&
            ((*(char *)(param_1 + 0x1294) != '\t' || (bVar5)))) {
      if (((*(char *)(param_1 + 0x1264) != '\0') || (0.0 < *(float *)(param_1 + 0x1318))) ||
         (*(char *)(param_1 + 0x125f) == '\0')) {
        pcVar22 = (char *)(param_1 + 0x3b8);
        if ((*pcVar22 != '\0') && (*(int *)(param_1 + 0x418) == 0xc)) goto LAB_1400c7b06;
      }
      else {
        bVar8 = *(byte *)(param_1 + 0x1265);
        fVar27 = (fVar35 + fVar28) * 0.5;
        fVar26 = *(float *)(param_1 + 0x133c);
        lVar15 = FUN_1401b4b9c();
        uVar31 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
        uVar30 = FUN_14008c478();
        iVar14 = FUN_14008c444(0xfffffff6,10);
        in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
        uVar16 = CONCAT44(uVar31,uVar30);
        FUN_14019a410(lVar15 + 200,0x23,
                      (float)iVar14 + (float)(int)((uint)bVar8 * -2 + 1) * fVar26 + fVar27 + 11.0,
                      local_354 - 6.0,uVar16,in_stack_fffffffffffffc80,0,uVar33);
        uVar30 = (undefined4)((ulonglong)uVar16 >> 0x20);
        if (DAT_14040a878 < 79.6842) {
          DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
        }
        lVar15 = FUN_1401b4b9c();
        uVar31 = FUN_14008c478();
        uVar39 = 0;
        in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
        in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar30,uVar31);
        FUN_14019a410(lVar15 + 200,0x23);
        if ((*(char *)(param_1 + 0x3b8) == '\0') || (*(int *)(param_1 + 0x418) != 0xc)) {
          DAT_14040a874 = DAT_14040a874 + 1;
          local_1ac = local_354;
          in_stack_fffffffffffffc78 =
               (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffffffffff00);
          local_1b0 = fVar27;
          FUN_140197940((char *)(param_1 + 0x3b8),0xc,&local_1b0,0,in_stack_fffffffffffffc78,
                        in_stack_fffffffffffffc80,uVar39,uVar33);
        }
        *(float *)(param_1 + 0x3bc) = fVar27;
        *(float *)(param_1 + 0x3c0) = local_354 + 8.0;
        if (*(char *)(param_1 + 0x1265) == '\0') {
          *(undefined4 *)(param_1 + 0x3cc) = 0x42b40000;
          DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
        }
        else {
          DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
          *(undefined4 *)(param_1 + 0x3cc) = 0x43870000;
          DAT_14040a874 = DAT_14040a874 + 1;
        }
      }
    }
    else if (*(short *)(param_1 + 0x1a) == 0x754) {
      lVar15 = FUN_1401b4b9c();
      uVar30 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
      uVar33 = FUN_14008c478();
      in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
      in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar30,uVar33);
      FUN_14019a410(lVar15 + 200,0x5f);
    }
  }
  else {
    pcVar22 = (char *)(param_1 + 0x3b8);
    if ((*pcVar22 == '\0') || (*(int *)(param_1 + 0x418) != 0xc)) {
      pcVar22 = (char *)(param_1 + 0x580);
      if ((*pcVar22 == '\0') || (*(int *)(param_1 + 0x5e0) != 0x4a)) goto LAB_1400c7b1b;
      DAT_14040a874 = DAT_14040a874 + 1;
    }
    else if (DAT_14040a878 < 2.42112) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
LAB_1400c7b06:
    *pcVar22 = '\0';
    pcVar22[0x60] = '\0';
    pcVar22[0x61] = '\0';
    pcVar22[0x62] = '\0';
    pcVar22[99] = '\0';
    pcVar22[0x68] = '\0';
    pcVar22[0x69] = '\0';
    pcVar22[0x6a] = '\0';
    pcVar22[0x6b] = '\0';
    FUN_14019951c();
  }
LAB_1400c7b1b:
  sVar11 = *(short *)(param_1 + 0x16);
  if (((((sVar11 == 0x145c) || (sVar11 == 0x1c82)) || (sVar11 == 0x1c80)) || (sVar11 == 0x1eee)) &&
     ((*(byte *)(param_1 + 0x1618) & 1) == 0)) {
    DAT_14040a874 = DAT_14040a874 + 1;
    if (*(short *)(param_1 + 0x16) != 0x145c) {
      iVar23 = (*(short *)(param_1 + 0x16) != 0x1c82) + 0x7e;
    }
    pcVar22 = (char *)(param_1 + 0x580);
    if ((*pcVar22 == '\0') || (*(int *)(param_1 + 0x5e0) != iVar23)) {
      in_stack_fffffffffffffc78 =
           (float *)CONCAT71((int7)((ulonglong)in_stack_fffffffffffffc78 >> 8),1);
      if (*(short *)(param_1 + 0x16) == 0x1eee) {
        iVar23 = 0x7f;
        DAT_14040a878 = DAT_14040a878 + 6.0;
        if (*(char *)(param_1 + 0x1265) == '\0') {
          local_190 = *(float *)(param_1 + 0x1230) + 34.0;
          uVar33 = 0x422c0000;
          pfVar21 = &local_190;
          local_18c = *(undefined4 *)(param_1 + 0x1234);
        }
        else {
          local_1a0 = *(float *)(param_1 + 0x1230) - 34.0;
          uVar33 = 0x42280000;
          pfVar21 = &local_1a0;
          local_19c = *(undefined4 *)(param_1 + 0x1234);
        }
      }
      else {
        local_180 = *(float *)(param_1 + 0x1230);
        pfVar21 = &local_180;
        uVar33 = 0;
        local_17c = *(undefined4 *)(param_1 + 0x1234);
      }
      FUN_140197940(pcVar22,iVar23,pfVar21,uVar33,in_stack_fffffffffffffc78);
      DAT_14040a878 = DAT_14040a878 + 85738.6;
    }
    if (*(short *)(param_1 + 0x16) == 0x1eee) {
      if (DAT_14040a878 < 69.4873) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
      if (*(char *)(param_1 + 0x1265) == '\0') {
        *(undefined4 *)(param_1 + 0x594) = 0x422c0000;
        *(undefined4 *)(param_1 + 0x58c) = 0x42080000;
        *(undefined4 *)(param_1 + 0x590) = 0x40000000;
        if (DAT_14040a878 < 188.801) {
          DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
        }
      }
      else {
        DAT_14040a878 = DAT_14040a878 + 50715.4;
        *(undefined4 *)(param_1 + 0x594) = 0x42280000;
        *(undefined4 *)(param_1 + 0x58c) = 0xc2080000;
        *(undefined4 *)(param_1 + 0x590) = 0x40000000;
      }
    }
    else {
      DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
      if (*(char *)(param_1 + 0x1265) == '\0') {
        *(undefined4 *)(param_1 + 0x594) = 0x42b40000;
      }
      else {
        DAT_14040a878 = DAT_14040a878 + 7.0;
        *(undefined4 *)(param_1 + 0x594) = 0x43870000;
      }
    }
    if ((*(char *)(param_1 + 0x130d) != '\0') ||
       (((*(char *)(param_1 + 0x1294) - 9U & 0xfc) == 0 && (*(char *)(param_1 + 0x1294) != '\n'))))
    {
      *pcVar22 = '\0';
      *(undefined4 *)(param_1 + 0x5e0) = 0;
      *(undefined4 *)(param_1 + 0x5e8) = 0;
      FUN_14019951c(pcVar22);
    }
  }
  else if ((*(char *)(param_1 + 0x580) != '\0') &&
          ((iVar23 = *(int *)(param_1 + 0x5e0), iVar23 == 0x21 || (iVar23 == 0x7e || iVar23 == 0x7f)
           ))) {
    *(char *)(param_1 + 0x580) = '\0';
    *(undefined4 *)(param_1 + 0x5e0) = 0;
    *(undefined4 *)(param_1 + 0x5e8) = 0;
    FUN_14019951c();
    if (DAT_14040a878 < 100.959) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
  }
  cVar3 = local_res10;
  if ((((*(short *)(param_1 + 0x16) == 0xc02) && (local_res10 != '\0')) &&
      (*(char *)(param_1 + 0x1267) == '\0')) && (uVar20 = FUN_1400b8f08(param_1), (uVar20 & 1) == 0)
     ) {
    FUN_14008c478(fVar35 - 4.0,fVar28 + 4.0);
    uVar30 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    lVar15 = FUN_1401b4b9c();
    uVar33 = FUN_14008c478();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar30,uVar33);
    FUN_14019a410(lVar15 + 200);
  }
  if ((*(short *)(param_1 + 0x10) == 0xd86) && (local_res20 != '\0')) {
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200);
  }
  cVar9 = FUN_14027c760();
  if (((cVar9 != '\0') && (*(short *)(param_1 + 0x16) != 0xecc)) &&
     ((cVar7 != '\0' &&
      (((*(char *)(param_1 + 0x1294) != '\t' && (*(char *)(param_1 + 0x130d) == '\0')) &&
       (*(char *)(param_1 + 0x1267) == '\0')))))) {
    uVar20 = FUN_1400b8f08();
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if ((uVar20 & 1) == 0) {
      if (*(char *)(param_1 + 0x1265) == '\0') {
        FUN_14008c478();
        uVar30 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
      }
      else {
        FUN_14008c478();
        uVar30 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
      }
      FUN_14008c478();
      FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x41f00000);
      in_stack_fffffffffffffc78 =
           (float *)CONCAT44(uVar30,180.0 - (float)*(byte *)(param_1 + 0x1265) * 180.0);
      FUN_14019a410();
    }
  }
  fVar26 = (float)local_res8;
  if ((*(short *)(param_1 + 0x1a) == 0x70c) && (cVar3 != '\0')) {
    uVar33 = FUN_14008c478();
    uVar30 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    FUN_1400ace38(param_1,&local_348,1,uVar33);
    fVar26 = (float)local_res8;
    DAT_14040a878 = DAT_14040a878 + 2831.42;
    FUN_14008c478();
    FUN_14008c478();
    FUN_1401b4b9c();
    uVar33 = FUN_14008c478();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar30,uVar33);
    FUN_14019a410();
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  fVar27 = local_350[0];
  if ((*(short *)(param_1 + 0x1a) == 0xdfa) && (cVar7 != '\0')) {
    FUN_1400ace38(param_1,&local_348,1,0x41300000);
    fVar27 = local_350[0];
    uVar31 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    DAT_14040a878 = DAT_14040a878 + 3.0;
    FUN_1401b4b9c();
    uVar30 = FUN_14008c478();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0xbf800000);
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar31,uVar30);
    FUN_14019a410();
  }
  uVar38 = (uint)(in_stack_fffffffffffffc80 >> 0x20);
  if ((((*(short *)(param_1 + 0x20) == 0x137c) &&
       (pfVar21 = (float *)(param_1 + 0x1238),
       0.0 < ABS(*(float *)(param_1 + 0x123c)) + ABS(*pfVar21))) && (cVar7 != '\0')) &&
     ((*(byte *)(param_1 + 0x1226) & 1) == 0)) {
    local_300 = 0;
    local_2fc = 0;
    local_2f0 = *pfVar21;
    local_2ec = *(undefined4 *)(param_1 + 0x123c);
    uVar33 = FUN_14008bb6c(&local_2f0,&local_300);
    uVar30 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    DAT_14040a874 = DAT_14040a874 + 0x37;
    FUN_14008c478();
    FUN_14008c478();
    lVar15 = FUN_1401b4b9c();
    FUN_14000ebec(pfVar21);
    in_stack_fffffffffffffc80 = (ulonglong)uVar38 << 0x20;
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar30,uVar33);
    FUN_14019a410(lVar15 + 200);
  }
  uVar38 = (uint)(in_stack_fffffffffffffc80 >> 0x20);
  if (((*(short *)(param_1 + 0x10) == 0x1a7e) &&
      (pfVar21 = (float *)(param_1 + 0x1238),
      0.0 < ABS(*(float *)(param_1 + 0x123c)) + ABS(*pfVar21))) &&
     ((cVar7 != '\0' && ((*(byte *)(param_1 + 0x1226) & 1) == 0)))) {
    local_2e0 = 0;
    local_2dc = 0;
    local_2d0 = *pfVar21;
    local_2cc = *(undefined4 *)(param_1 + 0x123c);
    uVar33 = FUN_14008bb6c(&local_2d0,&local_2e0);
    uVar30 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    iVar23 = FUN_1402d3d58();
    if (iVar23 % 100 == 0x4b) {
      DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
    }
    FUN_14008c478();
    FUN_14008c478();
    DAT_14040a874 = DAT_14040a874 + 1;
    lVar15 = FUN_1401b4b9c();
    FUN_14000ebec(pfVar21);
    in_stack_fffffffffffffc80 = (ulonglong)uVar38 << 0x20;
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar30,uVar33);
    FUN_14019a410(lVar15 + 200);
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  }
  if (((*(short *)(param_1 + 0x16) == 0x2f8) &&
      (0.0 < ABS(*(float *)(param_1 + 0x123c)) + ABS(*(float *)(param_1 + 0x1238)))) &&
     ((cVar7 != '\0' &&
      (((*(byte *)(param_1 + 0x1226) & 1) == 0 && (*(char *)(param_1 + 0x1267) == '\0')))))) {
    uVar20 = FUN_1400b8f08(param_1);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if ((uVar20 & 1) == 0) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200);
    }
  }
  if (((((*(short *)(param_1 + 0x16) == 0x1236) &&
        (0.0 < ABS(*(float *)(param_1 + 0x123c)) + ABS(*(float *)(param_1 + 0x1238)))) &&
       (cVar3 != '\0')) &&
      (((*(byte *)(param_1 + 0x1226) & 1) == 0 && (*(char *)(param_1 + 0x1267) == '\0')))) &&
     (uVar20 = FUN_1400b8f08(param_1), (uVar20 & 1) == 0)) {
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200);
  }
  if (((*(short *)(param_1 + 0x16) == 0x11b8) && (cVar3 != '\0')) &&
     ((0.0 < ABS(*(float *)(param_1 + 0x1238)) && (*(char *)(param_1 + 0x1267) == '\0')))) {
    uVar20 = FUN_1400b8f08(param_1);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if ((uVar20 & 1) == 0) {
      FUN_14008c478();
      FUN_14008c478((local_354 + local_340._4_4_) * 0.5);
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200);
    }
  }
  if ((((*(short *)(param_1 + 0x16) == 0x5d8) && (cVar7 != '\0')) &&
      ((*(byte *)(param_1 + 0x1226) & 1) == 0)) &&
     (((*(char *)(param_1 + 0x130d) == '\0' && (*(char *)(param_1 + 0x1294) != '\t')) &&
      ((*(char *)(param_1 + 0x1267) == '\0' && (uVar20 = FUN_1400b8f08(param_1), (uVar20 & 1) == 0))
      )))) {
    DAT_14040a874 = DAT_14040a874 + 0x12;
    iVar23 = FUN_14008c41c(4);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if (iVar23 == 0) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200,0x19,fVar27 - 8.0,fVar26,in_stack_fffffffffffffc78,
                    in_stack_fffffffffffffc80,0,0);
    }
    iVar23 = FUN_14008c41c(4);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if (iVar23 == 0) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200,0x19,fVar27 + 8.0,fVar26,in_stack_fffffffffffffc78,
                    in_stack_fffffffffffffc80,0,0);
    }
  }
  if (((*(short *)(param_1 + 0x16) == 0x6de) || (*(short *)(param_1 + 0x16) == 0x1038)) &&
     ((cVar7 != '\0' &&
      ((((*(byte *)(param_1 + 0x1226) & 1) == 0 && (0.0 < ABS(*(float *)(param_1 + 0x1238)))) &&
       (*(char *)(param_1 + 0x1267) == '\0')))))) {
    uVar20 = FUN_1400b8f08(param_1);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if ((uVar20 & 1) == 0) {
      fVar32 = *(float *)(param_1 + 0x1238);
      lVar15 = FUN_1401b4b9c();
      uVar30 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
      bVar8 = *(byte *)(param_1 + 0x1265);
      fVar34 = (float)FUN_14008c478();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,ABS(fVar32) * 0.1);
      in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar30,fVar34 + (float)(bVar8 == 0) * 180.0);
      FUN_14019a410(lVar15 + 200,0x2b,(float)((uint)bVar8 * 0x1e) + (fVar27 - 15.0),fVar26 - 7.0,
                    in_stack_fffffffffffffc78,in_stack_fffffffffffffc80,0,0);
    }
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if (((*(char *)(param_1 + 0x1267) != '\0') && (*(char *)(param_1 + 0x1261) != '\0')) &&
     ((0.0 < ABS(*(float *)(param_1 + 0x1238)) && (cVar7 != '\0')))) {
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 =
         (float *)CONCAT44((int)((ulonglong)in_stack_fffffffffffffc78 >> 0x20),
                           (float)(~-(*(byte *)(param_1 + 0x1265) != 0) & 0xb4));
    FUN_14019a410(lVar15 + 200,0xe8,
                  (float)((uint)*(byte *)(param_1 + 0x1265) * 0x1e) + (fVar27 - 15.0),fVar26,
                  in_stack_fffffffffffffc78,in_stack_fffffffffffffc80,0x3f800000,0);
    DAT_14040a874 = DAT_14040a874 + 1;
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if (((*(char *)(param_1 + 0x1262) != '\0') && (0.0 < ABS(*(float *)(param_1 + 0x1238)))) &&
     ((*(byte *)(param_1 + 0x1228) & 1) == 0)) {
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 =
         (float *)CONCAT44((int)((ulonglong)in_stack_fffffffffffffc78 >> 0x20),
                           (float)(~-(*(byte *)(param_1 + 0x1265) != 0) & 0xb4));
    FUN_14019a410(lVar15 + 200,0x119,
                  (float)((uint)*(byte *)(param_1 + 0x1265) * 0x1e) + (fVar27 - 15.0),fVar26,
                  in_stack_fffffffffffffc78,in_stack_fffffffffffffc80,0x3f800000,0);
  }
  if ((((*(short *)(param_1 + 0x16) == 0xa0e) && (cVar3 != '\0')) &&
      ((*(byte *)(param_1 + 0x1226) & 1) == 0)) &&
     ((0.0 < ABS(*(float *)(param_1 + 0x1238)) && (*(char *)(param_1 + 0x1267) == '\0')))) {
    uVar20 = FUN_1400b8f08(param_1);
    uVar38 = (uint)(in_stack_fffffffffffffc80 >> 0x20);
    if ((uVar20 & 1) == 0) {
      fVar34 = 270.0 - *(float *)(param_1 + 0x1238) * 0.1;
      fVar32 = 359.0;
      if (fVar34 <= 359.0) {
        fVar32 = fVar34;
      }
      fVar34 = 181.0;
      if (181.0 <= fVar32) {
        fVar34 = fVar32;
      }
      lVar15 = FUN_1401b4b9c();
      uVar33 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
      fVar32 = (float)FUN_14008c478();
      FUN_14008c478();
      in_stack_fffffffffffffc80 = (ulonglong)uVar38 << 0x20;
      in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar33,fVar32 + fVar34);
      FUN_14019a410(lVar15 + 200,0x82);
    }
  }
  if (((*(short *)(param_1 + 0x16) == 0x6cc) && (cVar7 != '\0')) &&
     (((*(byte *)(param_1 + 0x1226) & 1) == 0 &&
      (((*(char *)(param_1 + 0x130d) == '\0' && (*(char *)(param_1 + 0x1294) != '\t')) &&
       (*(char *)(param_1 + 0x1267) == '\0')))))) {
    iVar23 = FUN_14008c41c(3);
    if (iVar23 == 0) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200,0x50,fVar27 - 8.0,fVar26,in_stack_fffffffffffffc78,
                    in_stack_fffffffffffffc80,0,0);
    }
    iVar23 = FUN_14008c41c(3);
    if (iVar23 == 0) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200,0x50,fVar27 + 8.0,fVar26,in_stack_fffffffffffffc78,
                    in_stack_fffffffffffffc80,0,0);
    }
  }
  if (((*(short *)(param_1 + 0x1c) == 0x7a6) && (cVar7 != '\0')) &&
     (((*(byte *)(param_1 + 0x1226) & 1) == 0 &&
      ((*(char *)(param_1 + 0x130d) == '\0' && (*(char *)(param_1 + 0x1294) != '\t')))))) {
    DAT_14040a878 = DAT_14040a878 + 117081.0;
    iVar23 = FUN_14008c41c(8);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if (iVar23 == 0) {
      FUN_14008c478(fVar35 - 10.0,fVar28 + 10.0);
      FUN_14008c478();
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200,0x66);
    }
  }
  if ((((*(short *)(param_1 + 0x16) == 0x7a2) &&
       (pfVar21 = (float *)(param_1 + 0x1238),
       0.0 < ABS(*(float *)(param_1 + 0x123c)) + ABS(*pfVar21))) && (cVar3 != '\0')) &&
     (((lVar15 = FUN_1400a6e18(), 0.1 < *(float *)(lVar15 + 0x1320) &&
       ((*(byte *)(param_1 + 0x1226) & 1) == 0)) &&
      ((*(char *)(param_1 + 0x1267) == '\0' && (uVar20 = FUN_1400b8f08(param_1), (uVar20 & 1) == 0))
      )))) {
    local_2c0 = 0;
    local_2bc = 0;
    local_2b0 = *pfVar21;
    local_2ac = *(undefined4 *)(param_1 + 0x123c);
    fVar26 = (float)FUN_14008bb4c(&local_2b0,&local_2c0);
    fVar26 = (fVar26 * 180.0) / 3.141592;
    iVar23 = FUN_14008c41c(2);
    uVar38 = (uint)(in_stack_fffffffffffffc80 >> 0x20);
    if (iVar23 == 0) {
      lVar15 = FUN_1401b4b9c();
      uVar33 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
      FUN_14000ebec(pfVar21);
      in_stack_fffffffffffffc80 = (ulonglong)uVar38 << 0x20;
      in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar33,fVar26);
      FUN_14019a410(lVar15 + 200,0x50);
    }
    iVar23 = FUN_14008c41c(2);
    uVar38 = (uint)(in_stack_fffffffffffffc80 >> 0x20);
    if (iVar23 == 0) {
      lVar15 = FUN_1401b4b9c();
      uVar33 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
      FUN_14000ebec(pfVar21);
      in_stack_fffffffffffffc80 = (ulonglong)uVar38 << 0x20;
      in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar33,fVar26);
      FUN_14019a410(lVar15 + 200,0x50);
    }
  }
  if (((*(short *)(param_1 + 0x12) == 0x11a6) &&
      (0.0 < ABS(*(float *)(param_1 + 0x123c)) + ABS(*(float *)(param_1 + 0x1238)))) &&
     ((cVar7 != '\0' &&
      ((lVar15 = FUN_1400a6e18(), 0.1 < *(float *)(lVar15 + 0x1320) &&
       ((*(byte *)(param_1 + 0x1226) & 1) == 0)))))) {
    FUN_14008c478();
    FUN_14008c478();
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200,6);
  }
  if (((((*(short *)(param_1 + 0x16) == 0x71e) || (*(short *)(param_1 + 0x16) == 0x7ba)) &&
       (0.0 < ABS(*(float *)(param_1 + 0x123c)) + ABS(*(float *)(param_1 + 0x1238)))) &&
      ((cVar3 != '\0' && (lVar15 = FUN_1400a6e18(), 0.1 < *(float *)(lVar15 + 0x1320))))) &&
     (((*(byte *)(param_1 + 0x1226) & 1) == 0 &&
      ((*(char *)(param_1 + 0x1267) == '\0' && (uVar20 = FUN_1400b8f08(param_1), (uVar20 & 1) == 0))
      )))) {
    if (DAT_14040a878 < 75.0382) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    iVar23 = FUN_14008c41c(2);
    if (iVar23 == 0) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200,0x12);
    }
    iVar23 = FUN_14008c41c(2);
    if (iVar23 == 0) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200,0x12);
    }
  }
  uVar38 = (uint)(in_stack_fffffffffffffc80 >> 0x20);
  uVar16 = 0x5d;
  if ((0.0 < *(float *)(param_1 + 0x1318)) && (cVar7 != '\0')) {
    sVar11 = *(short *)(param_1 + 0x1c);
    if (sVar11 == 0x720) {
      lVar15 = FUN_1400a6e18();
      fVar26 = *(float *)(lVar15 + 0x1320);
      fVar27 = (float)FUN_14008c478();
      uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
      if (fVar26 <= fVar27) goto LAB_1400c9b4f;
      lVar15 = FUN_1401b4b9c();
      FUN_14008c478();
      lVar15 = lVar15 + 200;
      uVar16 = 0x5b;
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x40400000);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
LAB_1400c9b41:
      FUN_14019a410(lVar15,uVar16);
    }
    else {
      if (sVar11 == 0x60e) {
        lVar15 = FUN_1401b4b9c();
        FUN_14008c478();
        FUN_14008c478();
        lVar15 = lVar15 + 200;
        in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
        uVar16 = 8;
        in_stack_fffffffffffffc78 =
             (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
        goto LAB_1400c9b41;
      }
      if (sVar11 == 0x792) {
        lVar15 = FUN_1401b4b9c();
        FUN_14008c478();
        FUN_14008c478();
        lVar15 = lVar15 + 200;
        in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
        uVar16 = 0x5d;
        in_stack_fffffffffffffc78 =
             (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
        goto LAB_1400c9b41;
      }
      if (sVar11 == 0x7b2) {
        lVar15 = FUN_1401b4b9c();
        FUN_14008c478();
        FUN_14008c478();
        lVar15 = lVar15 + 200;
        uVar16 = 0x6b;
        in_stack_fffffffffffffc80 = CONCAT44(uVar38,0x3f800000);
        in_stack_fffffffffffffc78 =
             (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
        goto LAB_1400c9b41;
      }
      if (sVar11 == 0x18be) {
        lVar15 = FUN_1401b4b9c();
        uVar20 = (ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000;
        FUN_14019a410(lVar15 + 200,0x5d);
        lVar15 = FUN_1401b4b9c();
        in_stack_fffffffffffffc80 = CONCAT44(uVar38,0x3f99999a);
        in_stack_fffffffffffffc78 = (float *)(uVar20 & 0xffffffff00000000);
LAB_1400c9b38:
        lVar15 = lVar15 + 200;
        goto LAB_1400c9b41;
      }
      if (sVar11 == 0x68a) {
        lVar15 = FUN_1401b4b9c();
        in_stack_fffffffffffffc78 =
             (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
        FUN_14019a410(lVar15 + 200,0x2b);
        lVar15 = FUN_1401b4b9c();
LAB_1400c979e:
        in_stack_fffffffffffffc80 = CONCAT44(uVar38,0xbf800000);
        in_stack_fffffffffffffc78 =
             (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
        FUN_14019a410(lVar15 + 200,0x2b);
      }
      else {
        if (sVar11 == 0xc20) {
          lVar15 = FUN_1401b4b9c();
          FUN_14008c478();
          goto LAB_1400c979e;
        }
        if (sVar11 == 0x790) {
          if ((*(float *)(param_1 + 0x1238) != 0.0) || (*(float *)(param_1 + 0x123c) != 0.0)) {
            local_2a0 = *(undefined4 *)(param_1 + 0x1238);
            local_29c = *(undefined4 *)(param_1 + 0x123c);
            local_290 = 0;
            local_28c = 0;
            FUN_14008bb4c(&local_290,&local_2a0);
          }
          uVar30 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
          lVar15 = FUN_1401b4b9c();
          FUN_14008c478();
          FUN_14008c478();
          FUN_14019a410(lVar15 + 200,100);
          lVar15 = FUN_1401b4b9c();
          FUN_14008c478();
          uVar33 = FUN_14008c478();
          in_stack_fffffffffffffc80 = (ulonglong)uVar38 << 0x20;
          in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar30,uVar33);
          FUN_14019a410(lVar15 + 200,100);
        }
        else if ((*(short *)(param_1 + 0x12) == 0x6f4) && ((*(byte *)(param_1 + 0x1226) & 1) == 0))
        {
          lVar15 = FUN_1401b4b9c();
          uVar16 = 0x57;
          uVar33 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
          FUN_14019a410(lVar15 + 200,0x57);
          lVar15 = FUN_1401b4b9c();
          in_stack_fffffffffffffc80 = CONCAT44(uVar38,0x41f00000);
          in_stack_fffffffffffffc78 =
               (float *)CONCAT44(uVar33,145.0 - (float)*(byte *)(param_1 + 0x1265) * 110.0);
          goto LAB_1400c9b38;
        }
      }
    }
LAB_1400c9b4f:
    if (((*(short *)(param_1 + 0x16) == 0x8a8) && ((*(byte *)(param_1 + 0x1226) & 1) == 0)) &&
       (*(char *)(param_1 + 0x1267) == '\0')) {
      uVar20 = FUN_1400b8f08(param_1);
      uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
      if ((uVar20 & 1) == 0) {
        FUN_14008c478();
        lVar15 = FUN_1401b4b9c();
        in_stack_fffffffffffffc80 = CONCAT44(uVar33,0xbf800000);
        in_stack_fffffffffffffc78 =
             (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
        FUN_14019a410(lVar15 + 200,0x2b);
        iVar23 = FUN_1402d3d58();
        if (iVar23 % 100 == 0x60) {
          DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
        }
      }
    }
  }
  uVar38 = (uint)(in_stack_fffffffffffffc80 >> 0x20);
  if ((((*(short *)(param_1 + 0x1c) == 0x6e2) && (*(char *)(param_1 + 0x1261) == '\0')) &&
      (((*(byte *)(param_1 + 0x1226) & 1) == 0 &&
       ((*(char *)(param_1 + 0x1264) != '\0' || (0.0 < *(float *)(param_1 + 0x1318))))))) &&
     (param_5 != '\0')) {
    lVar15 = FUN_1401b4b9c();
    uVar33 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    FUN_14019a410(lVar15 + 200,0x52);
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = (ulonglong)uVar38 << 0x20;
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar33,*(undefined4 *)(param_1 + 0x1238));
    FUN_14019a410(lVar15 + 200,0x52);
  }
  uVar38 = (uint)(in_stack_fffffffffffffc80 >> 0x20);
  if (((((*(short *)(param_1 + 0x1c) == 0x1310) && (*(char *)(param_1 + 0x1261) == '\0')) &&
       ((*(byte *)(param_1 + 0x1226) & 1) == 0)) &&
      ((DAT_14040a878 = DAT_14040a878 + 6.0, *(char *)(param_1 + 0x1264) != '\0' ||
       (0.0 < *(float *)(param_1 + 0x1318))))) && (param_5 != '\0')) {
    DAT_14040a878 = DAT_14040a878 + 6.0;
    lVar15 = FUN_1401b4b9c();
    uVar33 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    FUN_14019a410(lVar15 + 200,0xee);
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = (ulonglong)uVar38 << 0x20;
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar33,*(undefined4 *)(param_1 + 0x1238));
    FUN_14019a410(lVar15 + 200,0xee);
  }
  if (((*(short *)(param_1 + 0x14) == 0x1352) || (*(short *)(param_1 + 0x16) == 0x18e4)) &&
     ((*(char *)(param_1 + 0x1261) == '\0' && ((*(byte *)(param_1 + 0x1226) & 1) == 0)))) {
    uVar20 = FUN_1400b8f08(param_1);
    uVar38 = (uint)(in_stack_fffffffffffffc80 >> 0x20);
    if (((uVar20 & 2) == 0) &&
       (((*(char *)(param_1 + 0x1264) != '\0' || (0.0 < *(float *)(param_1 + 0x1318))) &&
        (param_5 != '\0')))) {
      uVar33 = 0xee;
      if (*(short *)(param_1 + 0x16) == 0x18e4) {
        if (DAT_14040a878 < 184.143) {
          DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
        }
        FUN_1400d07ac(param_1);
        uVar33 = 0xfd;
      }
      uVar30 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
      lVar15 = FUN_1401b4b9c();
      FUN_14019a410(lVar15 + 200,uVar33);
      DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = (ulonglong)uVar38 << 0x20;
      in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar30,*(undefined4 *)(param_1 + 0x1238));
      FUN_14019a410(lVar15 + 200,uVar33);
    }
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if (((*(short *)(param_1 + 0x1c) == 0x6ca) &&
      (0.0 < ABS(*(float *)(param_1 + 0x123c)) + ABS(*(float *)(param_1 + 0x1238)))) &&
     ((cVar7 != '\0' && ((*(byte *)(param_1 + 0x1226) & 1) == 0)))) {
    iVar23 = FUN_1402d3d58();
    if (iVar23 % 100 == 0x2d) {
      DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
    }
    FUN_14008c478((local_354 + local_340._4_4_) * 0.5);
    DAT_14040a874 = DAT_14040a874 + 0x43;
    FUN_14008c478();
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200,0x4e);
  }
  if ((((*(short *)(param_1 + 0x16) == 0x137e) ||
       (cVar9 = FUN_14027bd20(*(undefined2 *)(param_1 + 0x16)), cVar9 != '\0')) ||
      (*(short *)(param_1 + 0x16) == 0x1ee4)) &&
     (((((((sVar11 = *(short *)(param_1 + 0x16), sVar11 != 0x8a8 && (sVar11 != 0x1038)) &&
          (sVar11 != 0x10a6)) &&
         ((0x10 < (ushort)(sVar11 - 0xe42U) &&
          (0.0 < ABS(*(float *)(param_1 + 0x123c)) + ABS(*(float *)(param_1 + 0x1238)))))) &&
        (cVar7 != '\0')) &&
       (((*(byte *)(param_1 + 0x1226) & 1) == 0 && (*(char *)(param_1 + 0x1267) == '\0')))) &&
      (uVar20 = FUN_1400b8f08(param_1), (uVar20 & 1) == 0)))) {
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 =
         (float *)CONCAT44((int)((ulonglong)in_stack_fffffffffffffc78 >> 0x20),
                           (float)(*(char *)(param_1 + 0x1265) == '\0') * 180.0);
    FUN_14019a410(lVar15 + 200);
  }
  if (((((*(short *)(param_1 + 0x16) == 0x10a6) &&
        (0.0 < ABS(*(float *)(param_1 + 0x123c)) + ABS(*(float *)(param_1 + 0x1238)))) &&
       (cVar3 != '\0')) &&
      (((*(byte *)(param_1 + 0x1226) & 1) == 0 && (*(char *)(param_1 + 0x1267) == '\0')))) &&
     (uVar20 = FUN_1400b8f08(param_1), (uVar20 & 1) == 0)) {
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 =
         (float *)CONCAT44((int)((ulonglong)in_stack_fffffffffffffc78 >> 0x20),0x43870000);
    FUN_14019a410(lVar15 + 200);
  }
  if (((*(short *)(param_1 + 0x18) == 0xc04) && (cVar7 != '\0')) &&
     (iVar23 = FUN_14008c41c(8), iVar23 == 0)) {
    DAT_14040a878 = DAT_14040a878 + 238570.0;
    lVar15 = FUN_1401b4b9c();
    uVar30 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    uVar33 = FUN_14008c478();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar30,uVar33);
    FUN_14019a410(lVar15 + 200);
  }
  if ((((*(short *)(param_1 + 0x16) == 0x8ac) && ((*(byte *)(param_1 + 0x1226) & 1) == 0)) &&
      (*(char *)(param_1 + 0x1267) == '\0')) &&
     (((0.0 < ABS(*(float *)(param_1 + 0x123c)) + ABS(*(float *)(param_1 + 0x1238)) &&
       (cVar3 != '\0')) || (local_res20 != '\0')))) {
    DAT_14040a878 = DAT_14040a878 + 1.0;
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 =
         (float *)CONCAT44((int)((ulonglong)in_stack_fffffffffffffc78 >> 0x20),0x43870000);
    FUN_14019a410(lVar15 + 200);
  }
  if (((*(short *)(param_1 + 0x16) == 0x498) &&
      (0.0 < ABS(*(float *)(param_1 + 0x123c)) + ABS(*(float *)(param_1 + 0x1238)))) &&
     ((cVar7 != '\0' &&
      ((((lVar15 = FUN_1400a6e18(), 0.1 < *(float *)(lVar15 + 0x1320) &&
         ((*(byte *)(param_1 + 0x1226) & 1) == 0)) && (*(char *)(param_1 + 0x1267) == '\0')) &&
       (uVar20 = FUN_1400b8f08(param_1), (uVar20 & 1) == 0)))))) {
    lVar15 = FUN_1400a6e18();
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if (0.5 < *(float *)(lVar15 + 0x1320)) {
LAB_1400ca795:
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0xbf800000);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200);
    }
    else {
      iVar23 = FUN_14008c41c(2);
      uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
      if (iVar23 == 0) goto LAB_1400ca795;
    }
    lVar15 = FUN_1400a6e18();
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if (*(float *)(lVar15 + 0x1320) <= 0.5) {
      iVar23 = FUN_14008c41c(2);
      uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
      if (iVar23 != 0) goto LAB_1400ca85e;
    }
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0xbf800000);
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200);
  }
LAB_1400ca85e:
  if (((*(short *)(param_1 + 0x16) == 0x1394) && (cVar7 != '\0')) &&
     ((lVar15 = FUN_1400a6e18(), 0.1 < *(float *)(lVar15 + 0x1320) &&
      (((*(byte *)(param_1 + 0x1226) & 1) == 0 && (*(char *)(param_1 + 0x1267) == '\0')))))) {
    uVar20 = FUN_1400b8f08(param_1);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if ((uVar20 & 1) == 0) {
      if (DAT_14040a878 < 187.198) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
      FUN_14008c478();
      FUN_14009045c(0x708);
      fVar26 = *(float *)(param_1 + 0x1234);
      FUN_14009045c(1000);
      floorf(fVar26);
      lVar15 = FUN_1401b4b9c();
      uVar20 = (ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000;
      FUN_14019a410(lVar15 + 200,0xe7);
      FUN_14008c478();
      FUN_14009045c(0x708);
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
      in_stack_fffffffffffffc78 = (float *)(uVar20 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200);
      DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    }
  }
  if ((((*(short *)(param_1 + 0x16) == 0x8a6) || (*(short *)(param_1 + 0x16) == 0xb34)) ||
      (*(short *)(param_1 + 0x16) == 0xc2e)) &&
     ((((0.0 < ABS(*(float *)(param_1 + 0x123c)) + ABS(*(float *)(param_1 + 0x1238)) &&
        (cVar7 != '\0')) &&
       ((lVar15 = FUN_1400a6e18(), 0.1 < *(float *)(lVar15 + 0x1320) &&
        (((*(byte *)(param_1 + 0x1226) & 1) == 0 && (*(char *)(param_1 + 0x1267) == '\0')))))) &&
      (uVar20 = FUN_1400b8f08(param_1), (uVar20 & 1) == 0)))) {
    lVar15 = FUN_1400a6e18();
    if ((0.5 < *(float *)(lVar15 + 0x1320)) && (iVar23 = FUN_14008c41c(3), iVar23 == 0)) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200);
    }
    lVar15 = FUN_1400a6e18();
    if ((0.5 < *(float *)(lVar15 + 0x1320)) && (iVar23 = FUN_14008c41c(3), iVar23 == 0)) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200);
    }
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if ((*(short *)(param_1 + 0x12) == 0x32e) && (cVar3 != '\0')) {
    DAT_14040a878 = DAT_14040a878 + 9.0;
    FUN_14008c478();
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    lVar15 = FUN_1401b4b9c();
    fVar26 = local_340._4_4_;
    floorf(local_340._4_4_);
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200);
  }
  else {
    fVar26 = local_340._4_4_;
  }
  if ((((*(short *)(param_1 + 0x16) == 0x8a8) && (cVar7 != '\0')) &&
      (iVar23 = FUN_14008c41c(2), iVar23 == 0)) && (*(char *)(param_1 + 0x1267) == '\0')) {
    uVar20 = FUN_1400b8f08(param_1);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if ((uVar20 & 1) == 0) {
      lVar15 = FUN_1401b4b9c();
      floorf(fVar26);
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200);
    }
  }
  if ((*(short *)(param_1 + 0x1c) == 0x334) && (cVar7 != '\0')) {
    FUN_14008c478();
    FUN_14009045c(0x708);
    DAT_14040a878 = DAT_14040a878 + 2.0;
    floorf(*(float *)(param_1 + 0x1234));
    FUN_14009045c(1000);
    DAT_14040a878 = DAT_14040a878 + 4.0;
    iVar23 = FUN_14008c41c(4);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if (iVar23 == 0) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200);
      DAT_14040a874 = DAT_14040a874 + 0x17;
    }
    iVar23 = FUN_14008c41c(4);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if (iVar23 == 0) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200);
    }
  }
  if ((*(short *)(param_1 + 0x1c) == 0x78e) && (cVar7 != '\0')) {
    FUN_14008c478();
    FUN_14009045c(0x708);
    floorf(*(float *)(param_1 + 0x1234));
    FUN_14009045c(1000);
    iVar23 = FUN_14008c41c(4);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if (iVar23 == 0) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200);
    }
    iVar23 = FUN_14008c41c(4);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if (iVar23 == 0) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200);
    }
  }
  if ((*(short *)(param_1 + 0x1c) == 0x1df6) && (cVar7 != '\0')) {
    FUN_14008c478();
    FUN_14009045c(0x708);
    DAT_14040a878 = DAT_14040a878 + 9.0;
    floorf(*(float *)(param_1 + 0x1234));
    FUN_14009045c(1000);
    iVar23 = FUN_14008c41c(4);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if (iVar23 == 0) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200);
    }
    iVar23 = FUN_14008c41c(4);
    uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
    if (iVar23 == 0) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200);
    }
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if (((*(short *)(param_1 + 0x10) == 0x12d4) && (cVar7 != '\0')) &&
     (*(char *)(param_1 + 0x1294) != '\x06')) {
    FUN_14008c478();
    FUN_14009045c(0x708);
    floorf(*(float *)(param_1 + 0x1234));
    FUN_14009045c(1000);
    FUN_14008c478();
    FUN_14009045c(0x708);
    lVar15 = FUN_1401b4b9c();
    uVar20 = (ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000;
    FUN_14019a410(lVar15 + 200,0xe7);
    DAT_14040a878 = DAT_14040a878 + 8.0;
    lVar15 = FUN_1401b4b9c();
    uVar20 = uVar20 & 0xffffffff00000000;
    FUN_14019a410(lVar15 + 200,0xe7);
    lVar15 = FUN_1401b4b9c();
    uVar20 = uVar20 & 0xffffffff00000000;
    FUN_14019a410(lVar15 + 200,0xe7);
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 = (float *)(uVar20 & 0xffffffff00000000);
    FUN_14019a410(lVar15 + 200);
    DAT_14040a878 = DAT_14040a878 + 5.0;
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if ((*(short *)(param_1 + 0x1a) == 0x1384) && (cVar7 != '\0')) {
    FUN_1402cfcd0();
    FUN_1402d0260();
    lVar15 = FUN_1401b4b9c();
    uVar20 = (ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000;
    FUN_14019a410(lVar15 + 200,0xe7);
    FUN_1402cfcd0();
    FUN_1402d0260();
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 = (float *)(uVar20 & 0xffffffff00000000);
    FUN_14019a410(lVar15 + 200);
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if (((*(short *)(param_1 + 0x1a) == 0x1f04) && (cVar7 != '\0')) &&
     ((*(byte *)(param_1 + 0x1226) & 1) == 0)) {
    FUN_14008c478();
    FUN_14009045c(0x708);
    lVar15 = FUN_1401b4b9c();
    uVar20 = (ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000;
    FUN_14019a410(lVar15 + 200,0x110);
    FUN_14008c478();
    FUN_14009045c(0x708);
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 = (float *)(uVar20 & 0xffffffff00000000);
    FUN_14019a410(lVar15 + 200);
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if ((*(short *)(param_1 + 0x1e) == 0x4a2) && (cVar3 != '\0')) {
    FUN_14008c478();
    FUN_14008c478();
    floorf(local_340._4_4_);
    DAT_14040a878 = DAT_14040a878 + 150886.0;
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200);
    DAT_14040a874 = DAT_14040a874 + 1;
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if ((*(short *)(param_1 + 0x10) == 0x2c6) && (cVar3 != '\0')) {
    FUN_14008c478();
    DAT_14040a874 = DAT_14040a874 + 1;
    lVar15 = FUN_1401b4b9c();
    fVar26 = local_340._4_4_;
    floorf(local_340._4_4_);
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200);
  }
  else {
    fVar26 = local_340._4_4_;
  }
  if ((*(short *)(param_1 + 0x18) == 0x1d6) && (cVar3 != '\0')) {
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    lVar15 = FUN_1401b4b9c();
    floorf(fVar26);
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200);
  }
  cVar9 = local_res20;
  if ((((*(short *)(param_1 + 0x18) == 0x318) || (*(short *)(param_1 + 0x18) == 0x966)) ||
      (*(short *)(param_1 + 0x18) == 0x2210)) && (local_res20 != '\0')) {
    lVar15 = FUN_1401b4b9c();
    floorf(fVar26);
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200);
  }
  if ((*(short *)(param_1 + 0x18) == 0x240) && (cVar9 != '\0')) {
    lVar15 = FUN_1401b4b9c();
    uVar33 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    bVar8 = *(byte *)(param_1 + 0x1265);
    floorf(local_340._4_4_);
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar33,(float)bVar8 * 180.0);
    FUN_14019a410(lVar15 + 200);
  }
  *(undefined1 *)(param_1 + 0x130c) = 0;
  if (((*(short *)(param_1 + 0x18) == 0x25a) && (cVar10 = FUN_1400d5f0c(param_1), cVar10 != '\0'))
     && (cVar3 != '\0')) {
    if (DAT_14040a878 < 27.4366) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    *(undefined1 *)(param_1 + 0x130c) = 1;
    iVar23 = FUN_14008c41c(2);
    uVar33 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    if (iVar23 == 0) {
      fVar26 = 6.0;
    }
    else {
      fVar26 = 27.0;
    }
    if (*(char *)(param_1 + 0x1265) == '\0') {
      fVar26 = fVar26 + fVar35;
    }
    else {
      fVar26 = fVar28 - fVar26;
    }
    local_348 = (char *)CONCAT44(local_348._4_4_,fVar26);
    lVar15 = FUN_1401b4b9c();
    bVar8 = *(byte *)(param_1 + 0x1265);
    floorf(local_340._4_4_);
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar33,(float)bVar8);
    FUN_14019a410(lVar15 + 200);
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if (*(short *)(param_1 + 0x10) == 0x23e) {
    if (cVar7 == '\0') goto LAB_1400cbd6e;
    DAT_14040a878 = DAT_14040a878 + 1.0;
    if (*(float *)(param_1 + 0x1238) <= 20.0) {
      if (-20.0 <= *(float *)(param_1 + 0x1238)) goto LAB_1400cbd61;
      lVar15 = FUN_1401b4b9c();
      FUN_14008c478();
      FUN_14008c478();
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
    }
    else {
      lVar15 = FUN_1401b4b9c();
      uVar30 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
      FUN_14008c478();
      FUN_14008c478();
      in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar30,0x43340000);
    }
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x3f800000);
    FUN_14019a410(lVar15 + 200);
  }
LAB_1400cbd61:
  if (cVar7 != '\0') {
    FUN_1400cf4c4(param_1);
  }
LAB_1400cbd6e:
  if (((*(short *)(param_1 + 0x14) == 0x798) && (cVar9 != '\0')) &&
     (uVar20 = FUN_1400b8f08(param_1), (uVar20 & 2) == 0)) {
    FUN_14008c478();
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200);
  }
  if (((*(short *)(param_1 + 0x1a) == 0x59e) || (*(short *)(param_1 + 0x1a) == 0x135c)) &&
     (cVar9 != '\0')) {
    FUN_1400ace38(param_1,&local_348,1,0x40800000);
    FUN_14008c478();
    FUN_14008c478();
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200);
  }
  if (((*(short *)(param_1 + 0x1a) == 0x72c) && (cVar7 != '\0')) &&
     (iVar23 = FUN_14008c41c(2), iVar23 != 0)) {
    FUN_1400ace38(param_1,&local_348,1,0x40a00000);
    uVar33 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    DAT_14040a878 = DAT_14040a878 + 105821.0;
    FUN_14008c478();
    FUN_14008c478();
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar33,0x43870000);
    FUN_14019a410(lVar15 + 200);
  }
  if (*(short *)(param_1 + 0x1a) == 0x1a64) {
    DAT_14040a874 = DAT_14040a874 + 0x34;
    FUN_1400ace38(param_1,&local_348,1,0x40a00000);
    uVar33 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    if (DAT_14040a878 < 184.69) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    FUN_14008c478();
    FUN_14008c478();
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar33,0x43870000);
    FUN_14019a410(lVar15 + 200);
  }
  uVar33 = (undefined4)(in_stack_fffffffffffffc80 >> 0x20);
  if ((*(short *)(param_1 + 0x10) == 0x5a2) && (cVar7 != '\0')) {
    FUN_14008c478();
    uVar30 = (undefined4)((ulonglong)in_stack_fffffffffffffc78 >> 0x20);
    FUN_14008c478();
    fVar26 = local_340._4_4_;
    floorf(local_340._4_4_);
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = CONCAT44(uVar33,0x41f00000);
    in_stack_fffffffffffffc78 = (float *)CONCAT44(uVar30,0x43870000);
    FUN_14019a410(lVar15 + 200);
  }
  else {
    fVar26 = local_340._4_4_;
  }
  if ((*(short *)(param_1 + 0x1e) == 0x5a4) && (cVar3 != '\0')) {
    DAT_14040a874 = DAT_14040a874 + 1;
    FUN_14008c478();
    FUN_14008c478();
    floorf(fVar26);
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200);
  }
  if ((*(short *)(param_1 + 0x1a) == 0xc8e) && (cVar3 != '\0')) {
    DAT_14040a878 = DAT_14040a878 + 231826.0;
    cVar3 = *(char *)(param_1 + 0x1265);
    FUN_1402cfcd0();
    FUN_1402d0260();
    FUN_1402cfcd0();
    if (cVar3 == '\0') {
      FUN_1402d0260();
      DAT_14040a874 = DAT_14040a874 + 0x2d;
    }
    else {
      FUN_1402d0260();
    }
    FUN_14008c478();
    FUN_14008c478();
    lVar15 = FUN_1401b4b9c();
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200);
  }
  if ((*(short *)(param_1 + 0x1e) == 0x5ee) && (cVar9 != '\0')) {
    bVar8 = *(byte *)(param_1 + 0x1265);
    lVar15 = FUN_1401b4b9c();
    fVar26 = local_340._4_4_;
    floorf(local_340._4_4_);
    floorf((0.75 - (float)bVar8 * 0.5) * (fVar28 - fVar35) + fVar35);
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200);
  }
  else {
    fVar26 = local_340._4_4_;
  }
  if ((((*(short *)(param_1 + 0x1c) == 0x688) &&
       (0.0 < ABS(*(float *)(param_1 + 0x123c)) + ABS(*(float *)(param_1 + 0x1238)))) &&
      (cVar7 != '\0')) &&
     ((lVar15 = FUN_1400a6e18(), 0.1 < *(float *)(lVar15 + 0x1320) &&
      ((*(byte *)(param_1 + 0x1226) & 1) == 0)))) {
    fVar27 = (float)FUN_14008c478();
    fVar32 = (float)FUN_14008c478();
    lVar15 = FUN_1401b4b9c();
    floorf(fVar32 + fVar26);
    floorf(fVar27 + fVar35);
    in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
    in_stack_fffffffffffffc78 = (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000)
    ;
    FUN_14019a410(lVar15 + 200);
    DAT_14040a878 = DAT_14040a878 + 282530.0;
  }
  if (*(int *)(param_1 + 0x1358) == 9) {
    fVar26 = (float)(int)((uint)*(byte *)(param_1 + 0x1265) * -2 + 1) *
             (*(float *)(param_1 + 0x133c) + 3.0) + local_350[0];
    if (DAT_14040a878 < 149.975) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    fVar28 = (float)local_res8 - 23.0;
    fVar27 = *(float *)(param_1 + 0x1340);
    if (0.4 < *(float *)(param_1 + 0x12d4)) {
      *(undefined4 *)(param_1 + 0x12d4) = 0x3ecccccd;
    }
    if (0.2 < *(float *)(param_1 + 0x12d4)) {
      do {
        lVar15 = FUN_1401b4b9c();
        iVar23 = FUN_14008c444(0,2);
        in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
        in_stack_fffffffffffffc78 =
             (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
        FUN_14019a410(lVar15 + 200,4,(float)(iVar23 * 10) + (fVar26 - 5.0),fVar28 + fVar27,
                      in_stack_fffffffffffffc78,in_stack_fffffffffffffc80,0,0);
        DAT_14040a878 = DAT_14040a878 + 6.0;
        *(float *)(param_1 + 0x12d4) = *(float *)(param_1 + 0x12d4) - 0.2;
        DAT_14040a874 = DAT_14040a874 + 0x10;
      } while (0.2 < *(float *)(param_1 + 0x12d4));
    }
  }
  else if (*(int *)(param_1 + 0x1358) == 0xe) {
    fVar28 = (float)local_res8 - 28.0;
    fVar26 = *(float *)(param_1 + 0x1340);
    fVar27 = (float)(int)((uint)*(byte *)(param_1 + 0x1265) * -2 + 1) *
             (*(float *)(param_1 + 0x133c) + 3.0) + local_350[0];
    if (0.2 < *(float *)(param_1 + 0x12d4)) {
      *(undefined4 *)(param_1 + 0x12d4) = 0x3e4ccccd;
    }
    if (0.1 < *(float *)(param_1 + 0x12d4)) {
      do {
        lVar15 = FUN_1401b4b9c();
        in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
        in_stack_fffffffffffffc78 =
             (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
        FUN_14019a410(lVar15 + 200,6,
                      (float)(((uint)*(byte *)(param_1 + 0x12ec) +
                              (uint)*(byte *)(param_1 + 0x12ec) * 4) * 2) + (fVar27 - 5.0),
                      fVar28 + fVar26,in_stack_fffffffffffffc78,in_stack_fffffffffffffc80,0,0);
        if (*(char *)(param_1 + 0x12ec) == '\0') {
          lVar15 = FUN_1401b4b9c();
          in_stack_fffffffffffffc80 = in_stack_fffffffffffffc80 & 0xffffffff00000000;
          in_stack_fffffffffffffc78 =
               (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
          FUN_14019a410(lVar15 + 200);
        }
        *(char *)(param_1 + 0x12ec) = '\x01' - *(char *)(param_1 + 0x12ec);
        *(float *)(param_1 + 0x12d4) = *(float *)(param_1 + 0x12d4) - 0.1;
        DAT_14040a874 = DAT_14040a874 + 1;
      } while (0.1 < *(float *)(param_1 + 0x12d4));
    }
  }
  else if (*(short *)(param_1 + 0x18) == 0x120) {
    floorf((fVar28 - fVar35) * 1.2 + fVar35);
    if (DAT_14040a878 < 180.153) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    floorf(fVar26);
    if (1.6 < *(float *)(param_1 + 0x12d4)) {
      *(undefined4 *)(param_1 + 0x12d4) = 0x3fcccccd;
    }
    if (0.8 < *(float *)(param_1 + 0x12d4)) {
      lVar15 = FUN_1401b4b9c();
      in_stack_fffffffffffffc78 =
           (float *)((ulonglong)in_stack_fffffffffffffc78 & 0xffffffff00000000);
      FUN_14019a410(lVar15 + 200);
      *(float *)(param_1 + 0x12d4) = *(float *)(param_1 + 0x12d4) - 0.8;
    }
  }
  iVar23 = *(int *)(param_1 + 0x1030);
  if (iVar23 == 0) {
    local_348 = (char *)(param_1 + 0x1038);
    if (*local_348 != '\0') {
      *local_348 = '\0';
      *(undefined4 *)(param_1 + 0x1098) = 0;
      *(undefined4 *)(param_1 + 0x10a0) = 0;
      FUN_14019951c(local_348);
      DAT_14040a874 = DAT_14040a874 + 1;
    }
  }
  else {
    iVar14 = 0x11;
    if (iVar23 - 0x1bfeU < 3) {
      iVar14 = 0x76;
    }
    if ((iVar23 == 0x13d6) || (iVar23 == 0x1406)) {
      iVar14 = 0x11;
    }
    else if (iVar23 - 0x1c02U < 5) {
      iVar14 = 0x77;
      DAT_14040a878 = DAT_14040a878 + 159148.0;
    }
    else if (iVar23 - 0x1408U < 0xf) {
      if (DAT_14040a878 < 49.4154) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
      iVar14 = 0x1d;
    }
    else if ((iVar23 == 0x13dc) || (iVar23 == 0x143c)) {
      iVar14 = 0x12;
    }
    else if (iVar23 - 0x143eU < 0xf) {
      DAT_14040a874 = DAT_14040a874 + 1;
      iVar14 = 0x1c;
    }
    else if ((iVar23 - 0x13d8U & 0xffffffbf) == 0) {
      iVar14 = 0x13;
    }
    else if (iVar23 - 0x141aU < 0xf) {
      iVar14 = 0x1e;
    }
    else if ((iVar23 == 0x13da) || (iVar23 == 0x142a)) {
      iVar14 = 0x14;
      if (DAT_14040a878 < 5.00223) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
    }
    else if (iVar23 - 0x142cU < 0xf) {
      DAT_14040a874 = DAT_14040a874 + 0xd;
      iVar14 = 0x1f;
    }
    local_348 = (char *)(param_1 + 0x1038);
    if (*local_348 == '\0') {
      local_27c = *(float *)(param_1 + 0x1254) + *(float *)(param_1 + 0x1234);
      local_280 = *(float *)(param_1 + 0x1250) + *(float *)(param_1 + 0x1230);
      FUN_140197940(local_348,local_27c,&local_280,0,
                    (ulonglong)in_stack_fffffffffffffc78 & 0xffffffffffffff00);
    }
    else if (*(int *)(param_1 + 0x1098) != iVar14) {
      *local_348 = '\0';
      *(undefined4 *)(param_1 + 0x1098) = 0;
      *(undefined4 *)(param_1 + 0x10a0) = 0;
      FUN_14019951c(local_348);
    }
    if (*(char *)(param_1 + 0x1265) == '\0') {
      *(float *)(param_1 + 0x103c) =
           *(float *)(param_1 + 0x1250) + *(float *)(param_1 + 0x1230) + 2.5;
      *(float *)(param_1 + 0x1040) =
           *(float *)(param_1 + 0x1254) + *(float *)(param_1 + 0x1234) + 0.5;
      if (DAT_14040a878 < 186.9) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
    }
    else {
      *(float *)(param_1 + 0x103c) =
           (*(float *)(param_1 + 0x1230) + *(float *)(param_1 + 0x1250)) - 2.5;
      *(float *)(param_1 + 0x1040) =
           *(float *)(param_1 + 0x1234) + *(float *)(param_1 + 0x1254) + 0.5;
      if (DAT_14040a878 < 164.35) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
    }
    if (*(char *)(param_1 + 0x130d) != '\0') {
      fVar26 = *(float *)(param_1 + 0x124c);
      fVar27 = *(float *)(param_1 + 0x1240) + 16.0;
      iVar23 = FUN_1402d3d58();
      if (iVar23 % 100 == 0x42) {
        DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
      }
      lVar15 = FUN_140246228(*(undefined8 *)(param_1 + 0x15d0));
      if (lVar15 != 0) {
        pfVar21 = (float *)FUN_14028f920(lVar15);
        fVar27 = *pfVar21 + 0.0;
        DAT_14040a874 = DAT_14040a874 + 1;
        fVar26 = pfVar21[1] - 16.0;
        local_res8._0_4_ = fVar27;
        local_res8._4_4_ = fVar26;
      }
      *(float *)(param_1 + 0x103c) = fVar27;
      *(float *)(param_1 + 0x1040) = fVar26;
    }
  }
  cVar3 = local_res18;
  cVar7 = local_res10;
  uVar25 = 0;
  plVar24 = *(longlong **)(param_1 + 0x1600);
  uVar20 = (ulonglong)((longlong)*(longlong **)(param_1 + 0x1608) + (7 - (longlong)plVar24)) >> 3;
  if (*(longlong **)(param_1 + 0x1608) < plVar24) {
    uVar20 = uVar25;
  }
  if (uVar20 != 0) {
    do {
      plVar4 = (longlong *)*plVar24;
      DAT_14040a874 = DAT_14040a874 + 1;
      if (plVar4 != (longlong *)0x0) {
        (**(code **)(*plVar4 + 0x108))(plVar4,param_1,cVar7,cVar3,local_res20,param_5);
      }
      plVar24 = plVar24 + 1;
      uVar25 = uVar25 + 1;
    } while (uVar25 != uVar20);
  }
  fVar26 = *(float *)(param_1 + 0x1230) + *(float *)(param_1 + 0x1250);
  fVar27 = *(float *)(param_1 + 0x1254) + *(float *)(param_1 + 0x1234);
  if (*(char *)(param_1 + 0x130d) == '\0') {
    if (((*(char *)(param_1 + 0x1294) == '\t') &&
        (lVar15 = FUN_1402461bc(*(undefined8 *)(param_1 + 0x15d0)), lVar15 != 0)) &&
       ((sVar11 = FUN_140292ca0(lVar15), sVar11 == 0x118 ||
        (((sVar11 = FUN_140292ca0(lVar15), sVar11 == 0x4e8 ||
          (sVar11 = FUN_140292ca0(lVar15), sVar11 == 0x1810)) ||
         (sVar11 = FUN_140292ca0(lVar15), sVar11 == 0x191a)))))) {
      pfVar21 = (float *)FUN_14028f920(lVar15);
      fVar26 = *pfVar21 + 0.0;
      fVar27 = pfVar21[1] + 8.0;
      DAT_14040a878 = DAT_14040a878 + 2.0;
      local_res8._0_4_ = fVar26;
      local_res8._4_4_ = fVar27;
    }
  }
  else {
    if (DAT_14040a878 < 18.4361) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    lVar15 = FUN_1402461bc(*(undefined8 *)(param_1 + 0x15d0));
    DAT_14040a874 = DAT_14040a874 + 1;
    if (lVar15 != 0) {
      pfVar21 = (float *)FUN_14028f920(lVar15);
      fVar26 = *pfVar21 + 0.0;
      fVar27 = pfVar21[1] + 8.0;
      local_res8._0_4_ = fVar26;
      local_res8._4_4_ = fVar27;
    }
  }
  uVar20 = 0;
  uVar38 = (*(uint *)(param_1 + 0x1224) >> 0x16 & 1) + (*(uint *)(param_1 + 0x1224) >> 0x15 & 1) * 2
  ;
  lVar15 = 9;
  pcVar22 = (char *)(param_1 + 0x8d);
  do {
    if (*pcVar22 == '\0') {
      *(float *)(pcVar22 + -0x61) = fVar26;
      *(float *)(pcVar22 + -0x5d) = fVar27;
      local_270 = fVar26;
      local_26c = fVar27;
    }
    pcVar22 = pcVar22 + 0x1c8;
    lVar15 = lVar15 + -1;
  } while (lVar15 != 0);
  plVar24 = *(longlong **)(param_1 + 0x1600);
  uVar25 = (ulonglong)((longlong)*(longlong **)(param_1 + 0x1608) + (7 - (longlong)plVar24)) >> 3;
  if (*(longlong **)(param_1 + 0x1608) < plVar24) {
    uVar25 = uVar20;
  }
  if (uVar25 != 0) {
    do {
      plVar4 = (longlong *)*plVar24;
      if ((plVar4 != (longlong *)0x0) &&
         (cVar7 = (**(code **)(*plVar4 + 0x148))(plVar4), cVar7 != '\0')) {
        local_320 = *(undefined4 *)((longlong)plVar4 + 0x8c);
        plVar4[2] = param_1;
        local_31c = (undefined4)plVar4[0x12];
        lVar15 = FUN_1400f0ecc(plVar4);
        *(undefined4 *)(lVar15 + 4) = local_320;
        *(undefined4 *)(lVar15 + 8) = local_31c;
        DAT_14040a874 = DAT_14040a874 + 1;
      }
      plVar24 = plVar24 + 1;
      uVar20 = uVar20 + 1;
    } while (uVar20 != uVar25);
  }
  iVar23 = 0;
  pcVar22 = (char *)(param_1 + 0x28);
  do {
    if ((*pcVar22 != '\0') &&
       ((uVar38 < 2 || ((iVar23 == 5 && (*(char *)(param_1 + 0x1294) == '\x04')))))) {
      FUN_140197788((longlong)iVar23 * 0x1c8 + 0x28 + param_1);
      DAT_14040a878 = DAT_14040a878 + 2.0;
    }
    iVar23 = iVar23 + 1;
    pcVar22 = pcVar22 + 0x1c8;
  } while (iVar23 < 9);
  if (uVar38 < 2) {
    FUN_1400cd254(param_1);
    local_308 = *(longlong **)(param_1 + 0x1200);
    local_res8 = (longlong *)*local_308;
    pcVar22 = (char *)(param_1 + 0x1038);
    if (local_res8 != local_308) {
      do {
        if ((char)local_res8[5] != '\0') {
          if (DAT_14040a878 < 46.2148) {
            DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
          }
          *(float *)((longlong)local_res8 + 0x2c) = fVar26;
          *(float *)(local_res8 + 6) = fVar27;
          local_250 = fVar26;
          local_24c = fVar27;
          FUN_140197788();
        }
        FUN_1400d3720(&local_res8,local_350,0);
        local_308 = *(longlong **)(param_1 + 0x1200);
        pcVar22 = local_348;
      } while (local_res8 != local_308);
    }
    if (*pcVar22 != '\0') {
      FUN_140197788(pcVar22);
    }
  }
  return;
}
