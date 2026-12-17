/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140b119f0(longlong param_1,longlong param_2,undefined8 param_3,longlong param_4)

{
  byte bVar1;
  uint uVar2;
  undefined4 uVar3;
  int iVar4;
  undefined8 uVar5;
  longlong lVar6;
  longlong lVar7;
  float fVar8;
  undefined4 uStackX_8;
  undefined4 uStackX_c;
  undefined8 *puStack_48;
  undefined8 uStack_40;
  undefined8 uStack_38;
  undefined8 uStack_30;
  
  if ((*(byte *)(param_4 + 0xc) & 4) == 0) {
    fVar8 = *(float *)(param_2 + 0x18);
    *(float *)(param_1 + 0x150) = *(float *)(param_2 + 0x1c) - *(float *)(param_1 + 0xc);
    *(float *)(param_1 + 0x14c) = fVar8 - *(float *)(param_1 + 8);
  }
  else {
    *(undefined4 *)(param_1 + 8) = *(undefined4 *)(param_4 + 0x18);
    *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(param_4 + 0x1c);
  }
  fVar8 = DAT_14235cbf0 - DAT_14235cbfc * 0.5;
  iVar4 = FUN_140ae4ee0(*(undefined8 *)(param_1 + 0x128));
  if (iVar4 < (int)fVar8) {
    fVar8 = *(float *)(param_2 + 0x20);
    *(float *)(param_1 + 0xf4) = *(float *)(param_1 + 0xf8) + fVar8;
    *(float *)(param_1 + 0xec) = *(float *)(param_1 + 0xf8) * 0.5 + fVar8;
    fVar8 = *(float *)(param_2 + 0x24);
    *(float *)(param_1 + 0x104) = *(float *)(param_1 + 0x108) + fVar8;
    *(float *)(param_1 + 0xfc) = *(float *)(param_1 + 0x108) * 0.5 + fVar8;
    *(byte *)(param_1 + 0x61) = (byte)(*(uint *)(param_2 + 0xc) >> 4) & 1;
    *(byte *)(param_1 + 0xe0) = (byte)(*(uint *)(param_2 + 0xc) >> 5) & 1;
    *(byte *)(param_1 + 0xe1) = (byte)(*(uint *)(param_2 + 0xc) >> 0x11) & 1;
    *(byte *)(param_1 + 0xe8) = (byte)(*(uint *)(param_2 + 0xc) >> 0x12) & 1;
    *(byte *)(param_1 + 0xe9) = (byte)(*(uint *)(param_2 + 0xc) >> 0x13) & 1;
    *(byte *)(param_1 + 0xea) = (byte)((uint)*(undefined4 *)(param_2 + 0xc) >> 0x1a) & 1;
    if ((*(uint *)(param_2 + 0xc) & 0x200000) == 0) {
      if (*(char *)(param_1 + 0x2988) == '\x19') {
        *(undefined1 *)(param_1 + 0x2988) = 3;
      }
    }
    else {
      FUN_1409da7f0(param_1 + 0x368);
    }
  }
  if ((*(byte *)(param_2 + 0xc) & 0x40) != 0) {
    FUN_140afd0c0(param_1);
  }
  if ((*(uint *)(param_2 + 0xc) & 0x10000) != 0) {
    uStack_40 = 0x7661772e6863;
    uStack_38 = 0xe;
    uStack_30 = 0xf;
    puStack_48 = (undefined8 *)0x756f2f6f69647561;
    FUN_140b05ec0(param_1,&puStack_48);
    if (*(longlong *)(param_1 + 0x128) == 0) {
      *(uint *)(param_1 + 0x13c) = *(uint *)(param_1 + 0x13c) | 0x10000;
    }
    FUN_1409b8f00(param_1 + 0x368,1);
  }
  lVar7 = param_1 + 0x368;
  if ((*(uint *)(param_2 + 0xc) & 0x10000000) != 0) {
    FUN_140afafe0(param_1);
  }
  if ((*(byte *)(param_2 + 0xc) & 0x80) != 0) {
    FUN_140afd690(param_1,0);
  }
  if ((*(uint *)(param_2 + 0xc) & 0x1000) != 0) {
    FUN_1409bea50(lVar7);
  }
  uVar2 = *(uint *)(param_2 + 0xc);
  uStackX_8 = *(undefined4 *)(param_4 + 0x2c);
  uStackX_c = *(undefined4 *)(param_4 + 0x30);
  FUN_140b0bc70(param_1,uVar2 >> 9 & 0xffffff01,uVar2 >> 0x16 & 0xffffff01,
                uVar2 >> 0x17 & 0xffffff01,(byte)(uVar2 >> 0x18) & 1,&uStackX_8);
  if ((*(uint *)(param_2 + 0xc) & 0x400) != 0) {
    uVar5 = FUN_140c9a690();
    lVar6 = FUN_140c9a6b0(uVar5,*(undefined4 *)(param_4 + 0x2c),*(undefined4 *)(param_4 + 0x30));
    if (lVar6 == 0) {
      FUN_1411f86b0(&UNK_141d69520);
    }
    else {
      uVar3 = *(undefined4 *)(param_4 + 0x14);
      if (*(longlong *)(param_1 + 0x128) == 0) {
        *(uint *)(param_1 + 0x13c) = *(uint *)(param_1 + 0x13c) | 0xc00;
      }
      bVar1 = *(byte *)(lVar6 + 0x55);
      *(uint *)(param_1 + 0xd4) = (uint)*(byte *)(lVar6 + 0x54);
      *(uint *)(param_1 + 0xd8) = (uint)bVar1;
      *(undefined4 *)(param_1 + 0x184) = uVar3;
      FUN_1409d5cb0(lVar7,lVar6);
    }
  }
  if ((*(uint *)(param_2 + 0xc) & 0x8000) != 0) {
    FUN_140b03240(param_1,*(undefined4 *)(param_4 + 0x14),*(undefined4 *)(param_4 + 0x2c),
                  *(undefined4 *)(param_4 + 0x30));
  }
  if ((*(uint *)(param_2 + 0xc) & 0x100) != 0) {
    *(undefined4 *)(param_1 + 8) = *(undefined4 *)(param_4 + 0x18);
    *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(param_4 + 0x1c);
    FUN_140afe2b0(param_1,0);
  }
  if ((*(uint *)(param_2 + 0xc) & 0x2000) != 0) {
    FUN_140b00390(param_1);
  }
  if ((*(uint *)(param_2 + 0xc) & 0x4000) != 0) {
    uStack_38 = 0;
    puStack_48 = (undefined8 *)0x0;
    uStack_40 = 0;
    uStack_30 = 0;
    puStack_48 = (undefined8 *)FUN_14061f3e0(0x20);
    uStack_38 = 0x18;
    uStack_30 = 0x1f;
    *puStack_48 = 0x626f2f6f69647561;
    puStack_48[1] = 0x6c6f635f7463656a;
    puStack_48[2] = 0x7661772e7463656c;
    *(undefined1 *)(puStack_48 + 3) = 0;
    FUN_140b05ec0(param_1,&puStack_48);
  }
  uVar2 = *(uint *)(param_2 + 0xc);
  if (((uVar2 >> 8 & 1) == 0) && (((uVar2 >> 9 & 1) != 0 || ((char)uVar2 < '\0')))) {
    FUN_1409bea40(lVar7);
  }
  _DAT_14235ba48 = _DAT_14235ba4c + 1.0;
  _DAT_14235ba40 = _DAT_14235ba4c * 0.5 + 1.0;
  return;
}
