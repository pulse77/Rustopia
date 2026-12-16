/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WorldObjectMap::Serialize(unsigned char*, int&, bool, bool) */

void __thiscall
WorldObjectMap::Serialize
          (WorldObjectMap *this,uchar *param_1,int *param_2,bool param_3,bool param_4)

{
  int iVar1;
  undefined8 *puVar2;
  WorldObjectMap *pWVar3;
  WorldObjectMap *pWVar4;
  long lVar5;
  uint uVar6;
  int iVar7;
  undefined **local_88;
  undefined8 local_80;
  undefined8 local_78;
  undefined8 uStack_70;
  long local_68;
  
  lVar5 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 0094bb04 with catch @ 0094ba9c */
  local_68 = ___stack_chk_guard;
  pWVar4 = this + 0x10;
  pWVar3 = *(WorldObjectMap **)pWVar4;
  if (pWVar3 == pWVar4) {
    uVar6 = 0;
  }
  else {
    uVar6 = 0;
    do {
      pWVar3 = *(WorldObjectMap **)pWVar3;
      uVar6 = uVar6 + 1;
    } while (pWVar3 != pWVar4);
  }
  if (300000 < uVar6) {
                    /* try { // try from 0094baf8 to 00a4bb03 has its CatchHandler @ 0094bb8c */
                    /* try { // try from 0094bb04 to 00a4bba3 has its CatchHandler @ 0094ba9c */
    LogErrorNoFlush("PERFNOTE: World is trying to load %d objects.  Rejecting load",(ulong)uVar6);
    return;
  }
  if (100000 < uVar6) {
    LogErrorNoFlush("PERFNOTE: World is trying to load %d objects",(ulong)uVar6);
  }
  if (param_3) {
    for (pWVar3 = *(WorldObjectMap **)pWVar4; pWVar3 != pWVar4; pWVar3 = *(WorldObjectMap **)pWVar3)
    {
      if ((*(short *)(pWVar3 + 0x20) == 0x176c) || (*(short *)(pWVar3 + 0x20) == 0x65a)) {
        uVar6 = uVar6 - 1;
      }
    }
                    /* catch() { ... } // from try @ 0094baf8 with catch @ 0094bb8c */
    *(uint *)(param_1 + *param_2) = uVar6;
    iVar7 = *param_2;
    *param_2 = iVar7 + 4;
    *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 8);
    *param_2 = *param_2 + 4;
    for (pWVar3 = *(WorldObjectMap **)(this + 0x10); pWVar3 != pWVar4;
        pWVar3 = *(WorldObjectMap **)pWVar3) {
      if (*(short *)(pWVar3 + 0x20) != 0x65a) {
        WorldObject::Serialize((WorldObject *)(pWVar3 + 0x10),param_1,param_2,true);
      }
    }
  }
  else {
    iVar1 = *(int *)(param_1 + *param_2);
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
    *(undefined4 *)(this + 8) = *(undefined4 *)(param_1 + iVar7);
    *param_2 = *param_2 + 4;
    if (0 < iVar1) {
      iVar7 = 0;
      do {
        local_78 = 0;
        uStack_70 = 0;
        local_80 = 0;
        local_88 = &PTR__WorldObject_0147dd88;
        puVar2 = operator_new(0x30);
        *puVar2 = 0;
        puVar2[1] = 0;
        *(int *)(puVar2 + 3) = (int)local_80;
        puVar2[2] = &PTR__WorldObject_0147dd88;
        *(int *)((long)puVar2 + 0x1c) = (int)((ulong)local_80 >> 0x20);
        puVar2[5] = uStack_70;
        puVar2[4] = local_78;
        FUN_010b9518(puVar2,pWVar4);
        WorldObject::~WorldObject((WorldObject *)&local_88);
        WorldObject::Serialize((WorldObject *)(*(long *)(this + 0x18) + 0x10),param_1,param_2,false)
        ;
        iVar7 = iVar7 + 1;
      } while (iVar7 < iVar1);
    }
    lVar5 = ___stack_chk_guard;
    if (!param_4) {
      pWVar3 = *(WorldObjectMap **)(this + 0x10);
      *(undefined4 *)(this + 8) = 0;
      if (pWVar3 != pWVar4) {
        iVar7 = 0;
        do {
          iVar7 = iVar7 + 1;
          *(int *)(pWVar3 + 0x24) = iVar7;
          pWVar3 = *(WorldObjectMap **)pWVar3;
        } while (pWVar3 != pWVar4);
        *(int *)(this + 8) = iVar7;
      }
    }
  }
  if (lVar5 != local_68) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
