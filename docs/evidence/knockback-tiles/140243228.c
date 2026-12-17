void FUN_140243228(longlong param_1,longlong param_2,undefined8 param_3,longlong param_4)

{
  uint uVar1;
  char cVar2;
  int iVar3;
  undefined8 uVar4;
  longlong lVar5;
  longlong lVar6;
  float fVar7;
  uint local_a8;
  undefined4 local_a4;
  undefined8 local_98;
  undefined8 local_90;
  undefined1 local_88 [8];
  undefined4 local_80;
  uint local_74;
  
  if ((*(uint *)(param_4 + 0xc) >> 2 & 1) == 0) {
    fVar7 = *(float *)(param_2 + 0x1c);
    *(float *)(param_1 + 0x1ec) = *(float *)(param_2 + 0x18) - *(float *)(param_1 + 8);
    *(float *)(param_1 + 0x1f0) = fVar7 - *(float *)(param_1 + 0xc);
  }
  else {
    *(undefined4 *)(param_1 + 8) = *(undefined4 *)(param_4 + 0x18);
    *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(param_4 + 0x1c);
  }
  fVar7 = DAT_14040b8b8 - DAT_14040b8c4 * 0.5;
  iVar3 = FUN_14023c658(*(undefined8 *)(param_1 + 0x1c8));
  if (iVar3 < (int)fVar7) {
    fVar7 = *(float *)(param_2 + 0x20);
    *(float *)(param_1 + 0x194) = *(float *)(param_1 + 0x198) + fVar7;
    *(float *)(param_1 + 0x18c) = *(float *)(param_1 + 0x198) * 0.5 + fVar7;
    fVar7 = *(float *)(param_2 + 0x24);
    *(float *)(param_1 + 0x1a4) = *(float *)(param_1 + 0x1a8) + fVar7;
    *(float *)(param_1 + 0x19c) = *(float *)(param_1 + 0x1a8) * 0.5 + fVar7;
    *(byte *)(param_1 + 0x131) = (byte)(*(uint *)(param_2 + 0xc) >> 4) & 1;
    *(byte *)(param_1 + 0x184) = (byte)(*(uint *)(param_2 + 0xc) >> 5) & 1;
    DAT_14040b7ac = DAT_14040b7ac + 1;
    *(byte *)(param_1 + 0x185) = (byte)(*(uint *)(param_2 + 0xc) >> 0x11) & 1;
    *(byte *)(param_1 + 0x187) = (byte)(*(uint *)(param_2 + 0xc) >> 0x12) & 1;
    *(byte *)(param_1 + 0x188) = (byte)(*(uint *)(param_2 + 0xc) >> 0x13) & 1;
    if (DAT_14040b7b0 < 184.914) {
      DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
    }
    *(byte *)(param_1 + 0x189) = (byte)((uint)*(undefined4 *)(param_2 + 0xc) >> 0x1a) & 1;
    if ((*(uint *)(param_2 + 0xc) >> 0x15 & 1) == 0) {
      if (*(char *)(param_1 + 0x165c) == '\x13') {
        *(undefined1 *)(param_1 + 0x165c) = 2;
      }
    }
    else {
      FUN_1400b8894(param_1 + 0x3c8);
    }
  }
  if ((*(uint *)(param_2 + 0xc) >> 6 & 1) != 0) {
    FUN_140244e04(param_1);
  }
  if ((*(byte *)(param_2 + 0xe) & 1) != 0) {
    DAT_14040b7b0 = DAT_14040b7b0 + 7.0;
    FUN_140244e70(param_1);
  }
  if ((*(uint *)(param_2 + 0xc) >> 7 & 1) != 0) {
    FUN_140244ee0(param_1);
  }
  if ((*(uint *)(param_2 + 0xc) >> 0xc & 1) != 0) {
    FUN_1400b72a4(param_1 + 0x3c8);
  }
  if ((*(uint *)(param_2 + 0xc) >> 9 & 1) != 0) {
    uVar4 = FUN_1401b4bb8();
    lVar5 = FUN_14029f354(uVar4,*(undefined4 *)(param_4 + 0x2c),*(undefined4 *)(param_4 + 0x30));
    if (lVar5 != 0) {
      if (*(int *)(param_1 + 0x24c) == 0x12) {
        FUN_140246f74(param_1,lVar5);
      }
      else if (*(int *)(param_1 + 0x24c) != 0x45) {
        uVar4 = FUN_1400a6e70();
        lVar6 = FUN_1401a9618(uVar4);
        if (lVar6 != 0) {
          uVar4 = FUN_1400a6e70();
          lVar6 = FUN_1401a9618(uVar4);
          if ((*(byte *)(lVar6 + 0x230) & 1) == 0) {
            uVar4 = FUN_1400a6e70();
            lVar6 = FUN_1401a9618(uVar4);
            if (*(int *)(lVar6 + 0x1e0) == 0) {
              uVar4 = FUN_1400a6e70();
              uVar4 = FUN_1401a9618(uVar4);
              uVar4 = FUN_140255c84(uVar4,&local_a8);
              cVar2 = FUN_14028f840(lVar5,uVar4);
              if (cVar2 != '\0') {
                local_a8 = *(uint *)(param_1 + 8);
                local_a4 = *(undefined4 *)(param_1 + 0xc);
                uVar4 = FUN_1400a6e70();
                uVar4 = FUN_1401a9618(uVar4);
                FUN_140248960(uVar4,&local_a8,param_1);
                FUN_1402cbb80(local_88,0,0x38);
                iVar3 = FUN_1402d3d58();
                if (iVar3 % 100 == 0x41) {
                  DAT_14040b7b0 = DAT_14040b7b0 + (float)(int)DAT_14040b7a8;
                }
                local_80 = *(undefined4 *)(param_1 + 0x48);
                local_74 = (uint)*(ushort *)(lVar5 + 0xc);
                local_88[0] = 0x17;
                lVar6 = FUN_1400a6e18();
                FUN_14028569c(4,local_88,0x38,0,
                              *(undefined8 *)(*(longlong *)(lVar6 + 0x1010) + 0xe8),1);
              }
            }
          }
        }
      }
      FUN_140244a88(param_1,lVar5);
    }
  }
  uVar1 = *(uint *)(param_2 + 0xc);
  if ((uVar1 >> 0x16 & 1) == 0) {
    if ((uVar1 >> 0x17 & 1) == 0) {
      if (((uVar1 & 0x1000000) != 0) &&
         ((int)(*(float *)(param_1 + 0x1c38) - *(float *)(param_1 + 0x1c44) * 0.5) < 3)) {
        fVar7 = (float)((int)(*(float *)(param_1 + 0x1c38) - *(float *)(param_1 + 0x1c44) * 0.5) + 1
                       );
        *(float *)(param_1 + 0x1c38) = *(float *)(param_1 + 0x1c44) * 0.5 + fVar7;
        *(float *)(param_1 + 0x1c40) = *(float *)(param_1 + 0x1c44) + fVar7;
      }
    }
    else {
      if (DAT_14040b7b0 < 68.6553) {
        DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
      }
      *(float *)(param_1 + 0x1c20) = *(float *)(param_1 + 0x1c24) + 0.0;
      *(float *)(param_1 + 0x1c18) = *(float *)(param_1 + 0x1c24) * 0.5 + 0.0;
      uVar4 = FUN_1400a6e70();
      lVar5 = FUN_1401a9618(uVar4);
      if (lVar5 != 0) {
        uVar4 = FUN_1400a6e70();
        lVar5 = FUN_1401a9618(uVar4);
        if ((*(byte *)(lVar5 + 0x230) & 1) == 0) {
          uVar4 = FUN_1400a6e70();
          lVar5 = FUN_1401a9618(uVar4);
          if (*(int *)(lVar5 + 0x1e0) == 0) {
            uVar4 = FUN_1401b4bb8();
            lVar5 = FUN_14029f354(uVar4,*(undefined4 *)(param_4 + 0x2c),
                                  *(undefined4 *)(param_4 + 0x30));
            if ((lVar5 != 0) && (cVar2 = FUN_14028ec90(lVar5), cVar2 == '\0')) {
              uVar4 = FUN_1400a6e70();
              uVar4 = FUN_1401a9618(uVar4);
              uVar4 = FUN_140255c84(uVar4,&local_a8);
              cVar2 = FUN_14028f840(lVar5,uVar4);
              if (cVar2 != '\0') {
                local_a8 = *(uint *)(param_1 + 8);
                local_a4 = *(undefined4 *)(param_1 + 0xc);
                uVar4 = FUN_1400a6e70();
                uVar4 = FUN_1401a9618(uVar4);
                FUN_140248960(uVar4,&local_a8,param_1);
                FUN_1402cbb80(local_88,0,0x38);
                local_80 = *(undefined4 *)(param_1 + 0x48);
                local_74 = (uint)*(ushort *)(lVar5 + 0xc);
                local_88[0] = 0x17;
                lVar5 = FUN_1400a6e18();
                FUN_14028569c(4,local_88,0x38,0,
                              *(undefined8 *)(*(longlong *)(lVar5 + 0x1010) + 0xe8),1);
              }
            }
          }
        }
      }
    }
  }
  else if ((*(float *)(param_1 + 0x1c18) - *(float *)(param_1 + 0x1c24) * 0.5 == 0.0) &&
          ((int)(*(float *)(param_1 + 0x1c08) - *(float *)(param_1 + 0x1c14) * 0.5) == 0)) {
    *(float *)(param_1 + 0x1c20) = *(float *)(param_1 + 0x1c24) + 1.0;
    *(float *)(param_1 + 0x1c18) = *(float *)(param_1 + 0x1c24) * 0.5 + 1.0;
    *(float *)(param_1 + 0x1c40) = *(float *)(param_1 + 0x1c44) + 0.0;
    *(float *)(param_1 + 0x1c38) = *(float *)(param_1 + 0x1c44) * 0.5 + 0.0;
    uVar4 = FUN_1401b4bb8();
    lVar5 = FUN_14029f354(uVar4,*(undefined4 *)(param_4 + 0x2c),*(undefined4 *)(param_4 + 0x30));
    if (lVar5 != 0) {
      FUN_1400ad098(param_1 + 0x3c8,lVar5);
    }
  }
  if ((*(uint *)(param_2 + 0xc) >> 10 & 1) != 0) {
    iVar3 = FUN_1402d3d58();
    if (iVar3 % 100 == 0x1b) {
      DAT_14040b7b0 = DAT_14040b7b0 + (float)(int)DAT_14040b7a8;
    }
    uVar4 = FUN_1401b4bb8();
    lVar5 = FUN_14029f354(uVar4,*(undefined4 *)(param_4 + 0x2c),*(undefined4 *)(param_4 + 0x30));
    if (lVar5 == 0) {
      DAT_14040b7b0 = DAT_14040b7b0 + 280469.0;
      FUN_1400999a8("All, hell naw");
    }
    else {
      FUN_140244d94(param_1,lVar5,*(undefined4 *)(param_4 + 0x14));
      DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
    }
  }
  if ((*(uint *)(param_2 + 0xc) >> 0xf & 1) != 0) {
    DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
    FUN_1402504f0(param_1,*(undefined4 *)(param_4 + 0x14),*(undefined4 *)(param_4 + 0x2c),
                  *(undefined4 *)(param_4 + 0x30));
  }
  if ((*(uint *)(param_2 + 0xc) >> 8 & 1) != 0) {
    *(undefined4 *)(param_1 + 8) = *(undefined4 *)(param_4 + 0x18);
    *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(param_4 + 0x1c);
    FUN_140245554(param_1,0);
    DAT_14040b7ac = DAT_14040b7ac + 1;
  }
  if ((*(uint *)(param_2 + 0xc) >> 0xd & 1) != 0) {
    FUN_14024c830(param_1);
  }
  if ((*(uint *)(param_2 + 0xc) >> 0xe & 1) != 0) {
    local_98 = 0;
    local_90 = 0xf;
    local_a8 = local_a8 & 0xffffff00;
    FUN_140004e60(&local_a8,"audio/object_collect.wav",0x18);
    FUN_1402448a4(param_1,&local_a8);
  }
  if (((*(uint *)(param_2 + 0xc) >> 8 & 1) == 0) && ((*(uint *)(param_2 + 0xc) & 0x280) != 0)) {
    FUN_1400b8a38(param_1 + 0x3c8);
  }
  DAT_14040b790 = DAT_14040b794 + 1.0;
  DAT_14040b788 = DAT_14040b794 * 0.5 + 1.0;
  return;
}
