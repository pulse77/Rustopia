undefined8 FUN_140299d74(longlong param_1,undefined2 *param_2,undefined1 param_3)

{
  longlong lVar1;
  undefined8 *puVar2;
  longlong lVar3;
  DWORD DVar4;
  DWORD DVar5;
  int iVar6;
  undefined8 uVar7;
  undefined8 *puVar8;
  longlong *plVar9;
  int local_res8 [2];
  
  FUN_140299fc0();
  DAT_14050be14 = DAT_14050be14 + 1;
  *(undefined2 *)(param_1 + 8) = *param_2;
  local_res8[0] = 2;
  iVar6 = 2;
  if (0xb < *(ushort *)(param_1 + 8)) {
    FUN_140006740("World::LoadFromMem() m_version %d > LATEST_TILE_FORMAT_VERSION(%d) might be vital error."
                  ,*(undefined2 *)(param_1 + 8),0xb);
    iVar6 = local_res8[0];
  }
  plVar9 = (longlong *)(param_1 + 0x68);
  local_res8[0] = iVar6 + 4;
  *(undefined4 *)(param_1 + 0x88) = *(undefined4 *)((longlong)iVar6 + (longlong)param_2);
  DAT_14050be14 = DAT_14050be14 + 1;
  FUN_140093cbc(plVar9,param_2,local_res8,0);
  DVar4 = GetTickCount();
  lVar1 = param_1 + 0x10;
  FUN_14029ee6c(lVar1,param_2,local_res8,0,param_3,*(undefined2 *)(param_1 + 8));
  DVar5 = GetTickCount();
  FUN_1400999a8("loading tiles took %d ms",DVar5 - DVar4);
  iVar6 = FUN_1402a08a0(lVar1);
  if (iVar6 == 0) {
    if (0xf < *(ulonglong *)(param_1 + 0x80)) {
      plVar9 = (longlong *)*plVar9;
    }
    FUN_140006740("Map %s failed load due to corruption",plVar9);
    uVar7 = 0;
  }
  else {
    DVar4 = GetTickCount();
    FUN_14029e5bc(param_1 + 0x48,param_2,local_res8,0,param_3);
    DVar5 = GetTickCount();
    FUN_1400999a8("loading objects took %d ms",DVar5 - DVar4);
    if (2 < *(ushort *)(param_1 + 8)) {
      *(undefined2 *)(param_1 + 0x8c) = *(undefined2 *)((longlong)local_res8[0] + (longlong)param_2)
      ;
      *(undefined2 *)(param_1 + 0x8e) =
           *(undefined2 *)((longlong)(local_res8[0] + 2) + (longlong)param_2);
      DAT_14050be18 = DAT_14050be18 + 202985.0;
      *(undefined2 *)(param_1 + 0x90) =
           *(undefined2 *)((longlong)(local_res8[0] + 4) + (longlong)param_2);
      iVar6 = local_res8[0] + 8;
      *(undefined2 *)(param_1 + 0x92) =
           *(undefined2 *)((longlong)(local_res8[0] + 6) + (longlong)param_2);
      if (DAT_14050be18 < 77.2367) {
        DAT_14050be14 = DAT_14050be14 - DAT_14050be10;
      }
      local_res8[0] = local_res8[0] + 0xc;
      *(undefined4 *)(param_1 + 0x94) = *(undefined4 *)((longlong)iVar6 + (longlong)param_2);
    }
    FUN_1402a02e4(lVar1);
    if (*(longlong *)(param_1 + 0x1a8) != 0) {
      puVar2 = *(undefined8 **)(param_1 + 0x1a0);
      for (puVar8 = (undefined8 *)*puVar2; puVar8 != puVar2; puVar8 = (undefined8 *)*puVar8) {
        lVar1 = puVar8[2];
        lVar3 = *(longlong *)(lVar1 + 0x28);
        if (lVar3 != 0) {
          *(undefined4 *)(lVar3 + 0x7c) = 0;
        }
        FUN_140292c44(lVar1,0x40);
      }
    }
    uVar7 = 1;
    *(undefined2 *)(param_1 + 8) = 0xb;
  }
  return uVar7;
}
