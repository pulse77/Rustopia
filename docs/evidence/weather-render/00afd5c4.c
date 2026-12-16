/* WARNING: Removing unreachable block (ram,0x00afd8fc) */
/* WARNING: Removing unreachable block (ram,0x00afd8bc) */
/* WARNING: Removing unreachable block (ram,0x00afd89c) */
/* WARNING: Removing unreachable block (ram,0x00afd8dc) */
/* WARNING: Removing unreachable block (ram,0x00afd91c) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Default::Background_Default() */

void __thiscall Background_Default::Background_Default(Background_Default *this)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 *puVar5;
  Background_Clouds *pBVar6;
  int *piVar7;
  SurfaceAnim *this_00;
  Surface *this_01;
  long lVar8;
  undefined1 auStack_b0 [8];
  long local_a8;
  undefined1 auStack_a0 [8];
  long local_98;
  undefined1 auStack_90 [8];
  long local_88;
  undefined1 auStack_80 [8];
  long local_78;
  undefined1 auStack_70 [8];
  long local_68 [2];
  long local_58;

  lVar4 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  Background::Background((Background *)this);
  this_00 = (SurfaceAnim *)(this + 0xa8);
  *(undefined ***)this = &PTR__Background_Default_0147e9b0;
  SurfaceAnim::SurfaceAnim(this_00);
  this[0x19] = (Background_Default)0x0;
  this[0x9c] = (Background_Default)0x0;
  *(undefined4 *)(this + 0xe0) = 2;
  FUN_010edbf8(local_68,"game/sun.rttex",auStack_70);
  Surface::LoadFile((Surface *)this_00,local_68,1);
                    /* catch() { ... } // from try @ 00afa67c with catch @ 00afd64c
                       catch() { ... } // from try @ 00afa87c with catch @ 00afd64c
                       catch() { ... } // from try @ 00afa998 with catch @ 00afd64c
                       catch() { ... } // from try @ 00afaac8 with catch @ 00afd64c
                       catch() { ... } // from try @ 00afad94 with catch @ 00afd64c
                       catch() { ... } // from try @ 00afb01c with catch @ 00afd64c
                       catch() { ... } // from try @ 00afb2bc with catch @ 00afd64c
                       catch() { ... } // from try @ 00afb498 with catch @ 00afd64c
                       catch() { ... } // from try @ 00afb69c with catch @ 00afd64c
                       catch() { ... } // from try @ 00afb8ac with catch @ 00afd64c
                       catch() { ... } // from try @ 00afbab0 with catch @ 00afd64c
                       catch() { ... } // from try @ 00afbb98 with catch @ 00afd64c
                       catch() { ... } // from try @ 00afbcc8 with catch @ 00afd64c
                       catch() { ... } // from try @ 00afbdd4 with catch @ 00afd64c
                       catch() { ... } // from try @ 00afbf04 with catch @ 00afd64c
                       catch() { ... } // from try @ 00afc010 with catch @ 00afd64c
                       catch() { ... } // from try @ 00afc140 with catch @ 00afd64c
                       catch() { ... } // from try @ 00afc24c with catch @ 00afd64c
                       catch() { ... } // from try @ 00afc37c with catch @ 00afd64c
                       catch() { ... } // from try @ 00afc40c with catch @ 00afd64c */
  if ((undefined8 *)(local_68[0] + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_68[0] + -8);
    do {
      iVar1 = *piVar7;
                    /* catch() { ... } // from try @ 00afbbec with catch @ 00afd800 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 00afc2a0 with catch @ 00afd8a8 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_68[0] + -0x18));
    }
  }
  SurfaceAnim::SetupAnim(this_00,1,1);
  puVar5 = operator_new__(0x128);
  this_01 = (Surface *)(puVar5 + 1);
  *puVar5 = 3;
  Surface::Surface(this_01);
                    /* catch() { ... } // from try @ 00afaca4 with catch @ 00afd698 */
  Surface::Surface((Surface *)(puVar5 + 0xd));
  Surface::Surface((Surface *)(puVar5 + 0x19));
  *(Surface **)(this + 0x118) = this_01;
  *(undefined4 *)(puVar5 + 8) = 2;
  *(undefined4 *)(puVar5 + 0x14) = 2;
  *(undefined4 *)(puVar5 + 0x20) = 2;
                    /* catch() { ... } // from try @ 00afaf30 with catch @ 00afd6d0 */
  FUN_010edbf8(&local_78,"game/hills3.rttex",auStack_80);
  Surface::LoadFile(this_01,&local_78,1);
  if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_78 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_78 + -0x18));
    }
  }
  lVar8 = *(long *)(this + 0x118);
                    /* catch() { ... } // from try @ 00afb1d0 with catch @ 00afd708 */
  FUN_010edbf8(&local_88,"game/hills2.rttex",auStack_90);
  Surface::LoadFile((Surface *)(lVar8 + 0x60),&local_88,1);
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00afbe28 with catch @ 00afd838 */
    piVar7 = (int *)(local_88 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_88 + -0x18));
    }
  }
  lVar8 = *(long *)(this + 0x118);
                    /* catch() { ... } // from try @ 00afb924 with catch @ 00afd740 */
  FUN_010edbf8(&local_98,"game/hills1.rttex",auStack_a0);
  Surface::LoadFile((Surface *)(lVar8 + 0xc0),&local_98,1);
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_98 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* catch() { ... } // from try @ 00afc064 with catch @ 00afd870 */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_98 + -0x18));
                    /* catch() { ... } // from try @ 00afae9c with catch @ 00afd918 */
    }
  }
  *(undefined8 *)(this + 0x28) = 0x3f8000003f800000;
  pBVar6 = operator_new(0x98);
                    /* catch() { ... } // from try @ 00afa7a4 with catch @ 00afd778 */
  FUN_010edbf8(&local_a8,"game/cloud.rttex",auStack_b0);
  Background_Clouds::Background_Clouds(pBVar6,this,&local_a8,0,0);
  *(Background_Clouds **)(this + 0xa0) = pBVar6;
                    /* catch() { ... } // from try @ 00afabe4 with catch @ 00afd7b0 */
  if ((undefined8 *)(local_a8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_a8 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_a8 + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 00afae70 with catch @ 00afd7b8 */
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
                    /* catch() { ... } // from try @ 00afb110 with catch @ 00afd7c0 */
                    /* catch() { ... } // from try @ 00afb9e0 with catch @ 00afd7c8 */
  if (lVar4 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
