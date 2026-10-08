
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_140099300(longlong param_1,byte *param_2,undefined8 param_3,int *param_4)

{
  undefined8 uVar1;
  byte bVar2;
  byte bVar3;
  byte bVar4;
  undefined4 uVar5;
  uint uVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  undefined1 *puVar10;
  undefined4 *puVar11;
  byte *pbVar12;
  int iVar13;
  undefined1 auStack_a8 [32];
  undefined8 local_88;
  undefined8 local_80;
  undefined4 local_78;
  byte *local_70;
  undefined8 local_68;
  undefined1 local_60;
  undefined7 uStack_5f;
  undefined8 local_50;
  ulonglong local_48;
  ulonglong local_40;

  local_68 = 0xfffffffffffffffe;
  local_40 = DAT_1403fff60 ^ (ulonglong)auStack_a8;
  bVar2 = *param_2;
  pbVar12 = param_2 + 1;
  iVar13 = 0;
  local_70 = param_2;
  if (bVar2 != 0) {
    do {
      bVar3 = *pbVar12;
      bVar4 = pbVar12[1];
      if (bVar4 == 1) {
        uVar5 = *(undefined4 *)(pbVar12 + 2);
        local_88 = CONCAT44(local_88._4_4_,uVar5);
        puVar11 = (undefined4 *)(param_1 + (ulonglong)bVar3 * 0x48);
        *puVar11 = 1;
        puVar11[4] = uVar5;
LAB_140099513:
        pbVar12 = pbVar12 + 6;
LAB_140099517:
        if (*(longlong *)(puVar11 + 0x10) != 0) {
          FUN_14000b018();
        }
      }
      else {
        if (bVar4 != 2) {
          if (bVar4 == 3) {
            uVar1 = *(undefined8 *)(pbVar12 + 2);
            pbVar12 = pbVar12 + 10;
            puVar11 = (undefined4 *)(param_1 + (ulonglong)bVar3 * 0x48);
            *puVar11 = 3;
            local_88._0_4_ = (undefined4)uVar1;
            puVar11[4] = (undefined4)local_88;
            local_88._4_4_ = (undefined4)((ulonglong)uVar1 >> 0x20);
            puVar11[5] = local_88._4_4_;
            local_88 = uVar1;
          }
          else {
            if (bVar4 != 4) {
              if (bVar4 == 5) {
                uVar5 = *(undefined4 *)(pbVar12 + 2);
                puVar11 = (undefined4 *)(param_1 + (ulonglong)bVar3 * 0x48);
                *puVar11 = 5;
              }
              else {
                if (bVar4 == 8) {
                  uVar5 = *(undefined4 *)(pbVar12 + 2);
                  uVar7 = *(undefined4 *)(pbVar12 + 6);
                  uVar8 = *(undefined4 *)(pbVar12 + 10);
                  uVar9 = *(undefined4 *)(pbVar12 + 0xe);
                  pbVar12 = pbVar12 + 0x12;
                  puVar11 = (undefined4 *)(param_1 + (ulonglong)bVar3 * 0x48);
                  *puVar11 = 8;
                  puVar11[4] = uVar5;
                  puVar11[5] = uVar7;
                  puVar11[6] = uVar8;
                  puVar11[7] = uVar9;
                  goto LAB_140099517;
                }
                if (bVar4 != 9) {
                  FUN_1400999a8("unknown var type");
                  if (param_4 != (int *)0x0) {
                    *param_4 = 0;
                  }
                  return 0;
                }
                uVar5 = *(undefined4 *)(pbVar12 + 2);
                puVar11 = (undefined4 *)(param_1 + (ulonglong)bVar3 * 0x48);
                *puVar11 = 9;
              }
              puVar11[4] = uVar5;
              goto LAB_140099513;
            }
            uVar1 = *(undefined8 *)(pbVar12 + 2);
            local_78 = *(undefined4 *)(pbVar12 + 10);
            pbVar12 = pbVar12 + 0xe;
            puVar11 = (undefined4 *)(param_1 + (ulonglong)bVar3 * 0x48);
            *puVar11 = 4;
            local_80._0_4_ = (undefined4)uVar1;
            puVar11[4] = (undefined4)local_80;
            local_80._4_4_ = (undefined4)((ulonglong)uVar1 >> 0x20);
            puVar11[5] = local_80._4_4_;
            puVar11[6] = local_78;
            local_80 = uVar1;
          }
          goto LAB_140099517;
        }
        uVar6 = *(uint *)(pbVar12 + 2);
        local_48 = 0xf;
        local_50 = 0;
        local_60 = 0;
        if (uVar6 == 0) {
          local_60 = 0;
          local_50 = 0;
        }
        else {
          FUN_140014bfc(&local_60,(ulonglong)uVar6,0);
        }
        puVar10 = &local_60;
        if (0xf < local_48) {
          puVar10 = (undefined1 *)CONCAT71(uStack_5f,local_60);
        }
        FUN_1402c9a10(puVar10,pbVar12 + 6);
        pbVar12 = pbVar12 + 6 + uVar6;
        FUN_1400985f0(param_1 + (ulonglong)bVar3 * 0x48,&local_60);
        if (0xf < local_48) {
          FUN_140004184(CONCAT71(uStack_5f,local_60),local_48 + 1);
        }
      }
      iVar13 = iVar13 + 1;
      param_2 = local_70;
    } while (iVar13 < (int)(uint)bVar2);
  }
  if (param_4 != (int *)0x0) {
    *param_4 = (int)pbVar12 - (int)param_2;
  }
  return 1;
}
