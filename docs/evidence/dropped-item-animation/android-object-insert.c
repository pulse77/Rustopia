/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WorldObjectMap::InsertItem(eItemID, CL_Vec2<float>, int, eInventoryBits) */

long __thiscall
WorldObjectMap::InsertItem
          (WorldObjectMap *this,undefined2 param_2,undefined4 *param_3,undefined1 param_4,
          undefined1 param_5)

{
  int iVar1;
  long lVar2;
  undefined4 uVar3;
  undefined8 *puVar4;
  BaseApp *this_00;
  long lVar5;
  undefined **local_78;
  undefined8 local_70;
  undefined8 local_68;
  undefined8 uStack_60;
  long local_58;

  lVar2 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  local_78 = &PTR__WorldObject_0147dd88;
  local_70 = 0;
  local_68 = 0;
  uStack_60 = 0;
  puVar4 = operator_new(0x30);
  puVar4[1] = 0;
  *(int *)(puVar4 + 3) = (int)local_70;
  *puVar4 = 0;
  puVar4[2] = &PTR__WorldObject_0147dd88;
  *(int *)((long)puVar4 + 0x1c) = (int)((ulong)local_70 >> 0x20);
  puVar4[5] = uStack_60;
  puVar4[4] = local_68;
  FUN_010b9518(puVar4,this + 0x10);
  WorldObject::~WorldObject((WorldObject *)&local_78);
  lVar5 = *(long *)(this + 0x18);
  *(undefined2 *)(lVar5 + 0x20) = param_2;
  *(undefined1 *)(lVar5 + 0x22) = param_4;
  *(undefined4 *)(lVar5 + 0x18) = *param_3;
  *(undefined4 *)(lVar5 + 0x1c) = param_3[1];
  iVar1 = *(int *)(this + 8);
  *(int *)(this + 8) = iVar1 + 1;
  *(int *)(lVar5 + 0x24) = iVar1 + 1;
  *(undefined1 *)(lVar5 + 0x23) = param_5;
  this_00 = (BaseApp *)GetBaseApp();
  BaseApp::GetActiveTimingSystem(this_00);
  uVar3 = GetTick();
  *(undefined4 *)(lVar5 + 0x28) = uVar3;
  if (lVar2 == local_58) {
    return lVar5 + 0x10;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
