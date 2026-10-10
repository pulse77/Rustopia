
void FUN_1400a852c(longlong param_1,undefined8 param_2,undefined8 param_3,undefined8 param_4)

{
  longlong *plVar1;
  int *piVar2;
  undefined8 *puVar3;
  int iVar4;
  longlong lVar5;
  longlong *plVar6;
  undefined8 uVar7;
  undefined1 local_res8 [8];
  undefined1 local_res10 [8];
  undefined8 local_30;
  longlong *plStack_28;
  
  if (*(longlong *)(param_1 + 0x1698) != 0) {
    local_30 = 0;
    plStack_28 = (longlong *)0x0;
    lVar5 = *(longlong *)(param_1 + 0x16a0);
    uVar7 = *(undefined8 *)(param_1 + 0x1698);
    if (lVar5 != 0) {
      LOCK();
      *(int *)(lVar5 + 8) = *(int *)(lVar5 + 8) + 1;
      UNLOCK();
    }
    FUN_140239a60(&local_30,uVar7,lVar5,param_4,0xfffffffffffffffe);
    uVar7 = FUN_140298680();
    FUN_1400d45b0(uVar7,&local_30);
    plVar6 = plStack_28;
    if (plStack_28 != (longlong *)0x0) {
      LOCK();
      plVar1 = plStack_28 + 1;
      lVar5 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_28)(plStack_28);
        LOCK();
        piVar2 = (int *)((longlong)plVar6 + 0xc);
        iVar4 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plStack_28 + 8))();
        }
      }
    }
  }
  puVar3 = (undefined8 *)(param_1 + 0x1718);
  FUN_1400d436c(puVar3,local_res8,*(undefined8 *)*puVar3,(undefined8 *)*puVar3);
  FUN_140004184(*puVar3,1,0x30);
  plVar6 = *(longlong **)(param_1 + 0x16a0);
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar6 + 1;
    lVar5 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar6)(plVar6);
      LOCK();
      piVar2 = (int *)((longlong)plVar6 + 0xc);
      iVar4 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  lVar5 = *(longlong *)(param_1 + 0x1660);
  if (lVar5 != 0) {
    FUN_140004184(lVar5,*(longlong *)(param_1 + 0x1670) - lVar5 >> 2,4);
    *(undefined8 *)(param_1 + 0x1660) = 0;
    *(undefined8 *)(param_1 + 0x1668) = 0;
    *(undefined8 *)(param_1 + 0x1670) = 0;
  }
  lVar5 = *(longlong *)(param_1 + 0x1648);
  if (lVar5 != 0) {
    FUN_140004184(lVar5,*(longlong *)(param_1 + 0x1658) - lVar5 >> 2,4);
    *(undefined8 *)(param_1 + 0x1648) = 0;
    *(undefined8 *)(param_1 + 0x1650) = 0;
    *(undefined8 *)(param_1 + 0x1658) = 0;
  }
  lVar5 = *(longlong *)(param_1 + 0x1630);
  if (lVar5 != 0) {
    FUN_140004184(lVar5,*(longlong *)(param_1 + 0x1640) - lVar5 >> 2,4);
    *(undefined8 *)(param_1 + 0x1630) = 0;
    *(undefined8 *)(param_1 + 0x1638) = 0;
    *(undefined8 *)(param_1 + 0x1640) = 0;
  }
  lVar5 = *(longlong *)(param_1 + 0x1600);
  if (lVar5 != 0) {
    FUN_140004184(lVar5,*(longlong *)(param_1 + 0x1610) - lVar5 >> 3,8);
    *(undefined8 *)(param_1 + 0x1600) = 0;
    *(undefined8 *)(param_1 + 0x1608) = 0;
    *(undefined8 *)(param_1 + 0x1610) = 0;
  }
  FUN_140257664(param_1 + 0x1360);
  puVar3 = (undefined8 *)(param_1 + 0x1200);
  FUN_1400d3e0c(puVar3,local_res10,*(undefined8 *)*puVar3,(undefined8 *)*puVar3);
  FUN_140004184(*puVar3,1,0x1f0);
  FUN_140178838(param_1 + 0x1038);
  _eh_vector_destructor_iterator_((void *)(param_1 + 0x28),0x1c8,9,FUN_140178838);
  return;
}


