
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Mascot::RenderForeground(CL_Vec2<float>, float) */

void __thiscall
Background_Mascot::RenderForeground(undefined8 param_1,Background_Mascot *this,undefined4 *param_3)

{
  uint uVar1;
  long lVar2;
  long lVar3;
  ItemInfoManager *pIVar4;
  long lVar5;
  uint uVar6;
  int iVar7;
  long lVar8;
  float fVar9;
  undefined4 local_88;
  undefined4 local_84;
  undefined4 local_80;
  undefined4 local_7c;
  undefined4 local_78;
  undefined4 local_74;
  undefined4 local_70;
  undefined4 local_6c;
  long local_68;
  
  lVar2 = ___stack_chk_guard;
  local_68 = ___stack_chk_guard;
  if (0.1 < (float)param_1) {
    lVar3 = GetCamera();
    fVar9 = 2.0 / *(float *)(lVar3 + 0x20);
    if (1.0 < fVar9) {
      fVar9 = 1.0;
    }
    uVar6 = (uint)((float)param_1 * 100.0 * fVar9);
    pIVar4 = (ItemInfoManager *)GetItemInfoManager();
    lVar3 = ItemInfoManager::GetItemByIDSafe(pIVar4,*(int *)(this + 0x270));
    pIVar4 = (ItemInfoManager *)GetItemInfoManager();
    lVar5 = ItemInfoManager::GetItemByIDSafe(pIVar4,*(int *)(this + 0x26c));
    if ((lVar3 == 0) || (lVar5 == 0)) {
      if (lVar5 != 0) {
        uVar1 = *(uint *)(this + 0x2a4);
        if (uVar1 < uVar6) {
          lVar3 = (ulong)uVar1 << 5;
          iVar7 = uVar6 - uVar1;
          do {
            local_80 = *param_3;
            local_7c = param_3[1];
            RenderItem(*(undefined4 *)(this + 0x28),*(undefined4 *)(this + 0x28),lVar5,
                       *(long *)(this + 0x2b0) + lVar3,&local_80);
            lVar3 = lVar3 + 0x20;
            iVar7 = iVar7 + -1;
          } while (iVar7 != 0);
        }
      }
    }
    else {
      uVar1 = *(uint *)(this + 0x2a4);
      if (uVar1 < uVar6) {
        lVar8 = (ulong)uVar1 << 5;
        iVar7 = uVar6 - uVar1;
        do {
          local_70 = *param_3;
          local_6c = param_3[1];
          RenderItem(*(undefined4 *)(this + 0x28),*(undefined4 *)(this + 0x28),lVar3,
                     *(long *)(this + 0x2b0) + lVar8,&local_70);
          local_78 = *param_3;
          local_74 = param_3[1];
          RenderItem(*(undefined4 *)(this + 0x28),*(undefined4 *)(this + 0x2a8),lVar5,
                     *(long *)(this + 0x2b0) + lVar8,&local_78);
          lVar8 = lVar8 + 0x20;
          iVar7 = iVar7 + -1;
        } while (iVar7 != 0);
      }
    }
    local_88 = *param_3;
    local_84 = param_3[1];
    Background_Customizable::RenderForegroundObjects(param_1,this,&local_88);
  }
  if (lVar2 == local_68) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

