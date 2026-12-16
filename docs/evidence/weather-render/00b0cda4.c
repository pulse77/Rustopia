
/* WARNING: Removing unreachable block (ram,0x00b0ce58) */
/* WARNING: Removing unreachable block (ram,0x00b0cf40) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Customizable::SortObjectVector(std::vector<Background_Customizable::RenderObject,
   std::allocator<Background_Customizable::RenderObject> >&) */

void __thiscall
Background_Customizable::SortObjectVector(Background_Customizable *this,vector *param_1)

{
  bool bVar1;
  int iVar2;
  char cVar3;
  long lVar4;
  long lVar5;
  int *piVar6;
  int iVar7;
  long lVar8;
  long lVar9;
  RenderObject aRStack_8b8 [576];
  long local_678;
  RenderObject aRStack_490 [16];
  int local_480;
  long local_250;
  long local_68;
  
  lVar4 = ___stack_chk_guard;
                    /* try { // try from 00b0cdd0 to 00c0db1b has its CatchHandler @ 00b0bd24 */
  local_68 = ___stack_chk_guard;
  lVar5 = *(long *)param_1;
  iVar7 = (int)(*(long *)(param_1 + 8) - lVar5 >> 3) * -0x1ecc07b3;
  if (iVar7 < 2) {
LAB_00b0cf60:
    if (lVar4 == local_68) {
      return;
    }
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  lVar8 = 1;
  do {
    RenderObject::RenderObject(aRStack_490,(RenderObject *)(lVar5 + lVar8 * 0x428));
    lVar5 = lVar8;
    do {
      lVar9 = lVar5 + -1;
      if (local_480 <= *(int *)(*(long *)param_1 + lVar9 * 0x428 + 0x10)) break;
      RenderObject::RenderObject(aRStack_8b8,(RenderObject *)(*(long *)param_1 + lVar5 * 0x428));
      RenderObject::operator=
                ((RenderObject *)(*(long *)param_1 + lVar5 * 0x428),
                 (RenderObject *)(*(long *)param_1 + lVar9 * 0x428));
      RenderObject::operator=((RenderObject *)(*(long *)param_1 + lVar9 * 0x428),aRStack_8b8);
      if ((undefined8 *)(local_678 + -0x18) != &DAT_016128d0) {
        piVar6 = (int *)(local_678 + -8);
        do {
          iVar2 = *piVar6;
          cVar3 = '\x01';
          bVar1 = (bool)ExclusiveMonitorPass(piVar6,0x10);
          if (bVar1) {
            *piVar6 = iVar2 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
                    /* catch() { ... } // from try @ 00b0c3b0 with catch @ 00b0ce64 */
        if (iVar2 < 1) {
          operator_delete((undefined8 *)(local_678 + -0x18));
        }
      }
      bVar1 = 1 < lVar5;
      lVar5 = lVar9;
    } while (bVar1);
    RenderObject::operator=
              ((RenderObject *)(*(long *)param_1 + (long)(int)lVar5 * 0x428),aRStack_490);
    if ((undefined8 *)(local_250 + -0x18) != &DAT_016128d0) {
      piVar6 = (int *)(local_250 + -8);
      do {
        iVar2 = *piVar6;
        cVar3 = '\x01';
        bVar1 = (bool)ExclusiveMonitorPass(piVar6,0x10);
        if (bVar1) {
          *piVar6 = iVar2 + -1;
          cVar3 = ExclusiveMonitorsStatus();
        }
      } while (cVar3 != '\0');
      if (iVar2 < 1) {
        operator_delete((undefined8 *)(local_250 + -0x18));
      }
    }
    lVar8 = lVar8 + 1;
    if (iVar7 <= lVar8) goto LAB_00b0cf60;
    lVar5 = *(long *)param_1;
  } while( true );
}

