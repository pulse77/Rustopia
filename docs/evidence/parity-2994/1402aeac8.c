
void FUN_1402aeac8(longlong param_1,longlong *param_2)

{
  undefined4 uVar1;
  undefined4 uVar2;
  ushort uVar3;
  undefined2 uVar4;
  longlong lVar5;
  char cVar6;
  undefined2 uVar7;
  short sVar8;
  undefined8 uVar9;
  undefined4 *puVar10;
  longlong lVar11;
  longlong *plVar12;
  undefined1 local_res8 [8];
  float local_88;
  float local_84;
  undefined4 local_78;
  undefined4 local_74;
  undefined4 local_68;
  undefined4 local_64;
  undefined4 local_58;
  undefined4 local_54;
  
  *(undefined1 *)(param_1 + 0x23a8) = 0;
  if (DAT_14050be90 < 54.1707) {
    DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
  }
  plVar12 = (longlong *)*param_2;
  if (plVar12 != (longlong *)param_2[1]) {
    do {
      lVar5 = *plVar12;
      local_88 = (float)*(byte *)(lVar5 + 10) * 32.0 - 4.0;
      local_84 = (float)*(byte *)(lVar5 + 0xb) * 32.0 + 4.0;
      if (DAT_14050be90 < 121.802) {
        DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
      }
      uVar9 = FUN_1401b4b80();
      puVar10 = (undefined4 *)FUN_1402a6e80(uVar9,local_res8,&local_88);
      uVar1 = *puVar10;
      uVar2 = puVar10[1];
      cVar6 = Tile_IsPlantedTree(lVar5);
      if (cVar6 == '\0') {
        DAT_14050be90 = DAT_14050be90 + 252958.0;
        uVar3 = *(ushort *)(lVar5 + 6);
        lVar11 = FUN_1400a20d8();
        if ((*(ushort *)((ulonglong)uVar3 * 0x378 + 0x72 + *(longlong *)(lVar11 + 8)) >> 0xd & 1) !=
            0) {
          local_78 = uVar1;
          local_74 = uVar2;
          FUN_1402aed48(param_1,*(undefined2 *)(lVar5 + 6),*(undefined2 *)(lVar5 + 0xe),&local_78,
                        0x80,lVar5,1,0);
        }
        uVar3 = *(ushort *)(lVar5 + 4);
        lVar11 = FUN_1400a20d8();
        if (*(int *)((ulonglong)uVar3 * 0x378 + 0x58 + *(longlong *)(lVar11 + 8)) == 0x1a) {
          uVar4 = *(undefined2 *)(lVar5 + 0xe);
          local_68 = uVar1;
          local_64 = uVar2;
          uVar7 = FUN_140292ca0(lVar5);
          FUN_1402aed48(param_1,uVar7,uVar4,&local_68,0x80,lVar5,0,1);
        }
        sVar8 = FUN_140292ca0(lVar5);
        if (sVar8 != 0) {
          uVar4 = *(undefined2 *)(lVar5 + 0xe);
          local_58 = uVar1;
          local_54 = uVar2;
          uVar7 = FUN_140292ca0(lVar5);
          FUN_1402aed48(param_1,uVar7,uVar4,&local_58,0x80,lVar5,0,0);
        }
      }
      else {
        DAT_14050be90 = DAT_14050be90 + 2606.61;
        WorldRenderer_DrawGrowingTreeShadow(param_1,lVar5,0x80);
      }
      plVar12 = plVar12 + 1;
    } while (plVar12 != (longlong *)param_2[1]);
  }
  return;
}

