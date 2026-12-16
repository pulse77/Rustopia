/* WARNING: Removing unreachable block (ram,0x0093fa28) */
/* WARNING: Removing unreachable block (ram,0x0093f9a0) */
/* WARNING: Removing unreachable block (ram,0x0093fa48) */
/* WARNING: Removing unreachable block (ram,0x0093fa08) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Tile::GetSewingMachineString(int, World*) */

void Tile::GetSewingMachineString(int param_1,World *param_2)

{
  char cVar1;
  bool bVar2;
  long lVar3;
  int iVar4;
  undefined4 uVar5;
  ulong uVar6;
  ItemInfoManager *pIVar7;
  TileExtra *this;
  long *plVar8;
  long *in_x8;
  long lVar9;
  int *piVar10;
  long local_70;
  long local_68;
  undefined1 auStack_60 [8];
  long local_58 [4];
  long local_38;

  lVar3 = ___stack_chk_guard;
                    /* try { // try from 0093f6b0 to 00a3f6e7 has its CatchHandler @ 0093f7a8 */
  uVar6 = (ulong)(uint)param_1;
  local_38 = ___stack_chk_guard;
  if (*(short *)(uVar6 + 4) == 0) {
    FUN_010edbf8();
  }
  else {
    lVar9 = *(long *)(uVar6 + 0x28);
                    /* try { // try from 0093f6e8 to 00a3f857 has its CatchHandler @ 0093f5e0 */
    if (lVar9 == 0) {
                    /* catch() { ... } // from try @ 0093f6b0 with catch @ 0093f7a8 */
      FUN_010edbf8();
    }
    else {
      if (0 < (int)((ulong)(*(long *)(lVar9 + 0x58) - *(long *)(lVar9 + 0x50)) >> 2)) {
        FUN_010edbf8(local_58,"Current project:\n",auStack_60);
        pIVar7 = (ItemInfoManager *)GetItemInfoManager();
        iVar4 = TileExtra::GetIDOfPersonWithAccessToLock(*(TileExtra **)(uVar6 + 0x28),0);
        lVar9 = ItemInfoManager::GetItemByIDSafe(pIVar7,iVar4);
        if (lVar9 != 0) {
          ItemInfo::GetBaseName(SUB81(lVar9,0));
          FUN_010ee654(local_58,&local_68);
          if ((undefined8 *)(local_68 + -0x18) != &DAT_016128d0) {
            piVar10 = (int *)(local_68 + -8);
            do {
              iVar4 = *piVar10;
              cVar1 = '\x01';
              bVar2 = (bool)ExclusiveMonitorPass(piVar10,0x10);
              if (bVar2) {
                *piVar10 = iVar4 + -1;
                cVar1 = ExclusiveMonitorsStatus();
              }
            } while (cVar1 != '\0');
                    /* try { // try from 0093f9b0 to 00a3f9c3 has its CatchHandler @ 0093fe18 */
            if (iVar4 < 1) {
              operator_delete((undefined8 *)(local_68 + -0x18));
            }
          }
        }
        this = *(TileExtra **)(uVar6 + 0x28);
        if ((int)((ulong)(*(long *)(this + 0x58) - *(long *)(this + 0x50)) >> 2) == 1) {
          *in_x8 = local_58[0];
          goto LAB_0093f95c;
        }
        uVar5 = TileExtra::GetIDOfPersonWithAccessToLock(this,1);
                    /* catch() { ... } // from try @ 0093f62c with catch @ 0093f7e0 */
        switch(uVar5) {
        case 0:
          FUN_010ee814(local_58,"\nstraight stitched to\n",0x16);
          break;
        case 1:
          FUN_010ee814(local_58,"\nlocking stitched to\n",0x15);
          break;
        case 2:
          FUN_010ee814(local_58,"\ntriple stretch stitched to\n",0x1c);
          break;
        case 3:
                    /* catch() { ... } // from try @ 0093f614 with catch @ 0093f834 */
                    /* catch() { ... } // from try @ 0093f698 with catch @ 0093f83c */
          FUN_010ee814(local_58,"\nzigzag stitched to\n",0x14);
          break;
        case 4:
          FUN_010ee814(local_58,"\novercasting stitched to\n",0x19);
          break;
        case 5:
                    /* catch() { ... } // from try @ 0093fba8 with catch @ 0093f868
                       catch() { ... } // from try @ 0093fea8 with catch @ 0093f868 */
          FUN_010ee814(local_58,"\nsaddle stitched to\n",0x14);
          break;
        case 6:
          FUN_010ee814(local_58,"\nblind stitched to\n",0x13);
        }
        pIVar7 = (ItemInfoManager *)GetItemInfoManager();
                    /* try { // try from 0093f8a0 to 00a3f8b3 has its CatchHandler @ 0093fd80 */
        iVar4 = TileExtra::GetIDOfPersonWithAccessToLock(*(TileExtra **)(uVar6 + 0x28),2);
        lVar9 = ItemInfoManager::GetItemByIDSafe(pIVar7,iVar4);
        if (lVar9 != 0) {
                    /* try { // try from 0093f8b8 to 00a3f8eb has its CatchHandler @ 0093fcb8 */
          ItemInfo::GetBaseName(SUB81(lVar9,0));
          plVar8 = (long *)FUN_010f03d0(&local_70,0,local_58[0],*(undefined8 *)(local_58[0] + -0x18)
                                       );
          *in_x8 = *plVar8;
          *plVar8 = (long)&DAT_016128e8;
                    /* try { // try from 0093f8ec to 00a3f903 has its CatchHandler @ 0093fd84 */
          if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 0093f9c8 to 00a3f9fb has its CatchHandler @ 0093fcf8 */
            piVar10 = (int *)(local_70 + -8);
            do {
              iVar4 = *piVar10;
              cVar1 = '\x01';
              bVar2 = (bool)ExclusiveMonitorPass(piVar10,0x10);
              if (bVar2) {
                *piVar10 = iVar4 + -1;
                cVar1 = ExclusiveMonitorsStatus();
              }
            } while (cVar1 != '\0');
            if (iVar4 < 1) {
                    /* try { // try from 0093fa3c to 00a3fa47 has its CatchHandler @ 0093ff60 */
              operator_delete((undefined8 *)(local_70 + -0x18));
            }
          }
          if ((undefined8 *)(local_58[0] + -0x18) != &DAT_016128d0) {
            piVar10 = (int *)(local_58[0] + -8);
            do {
              iVar4 = *piVar10;
              cVar1 = '\x01';
              bVar2 = (bool)ExclusiveMonitorPass(piVar10,0x10);
              if (bVar2) {
                *piVar10 = iVar4 + -1;
                cVar1 = ExclusiveMonitorsStatus();
              }
            } while (cVar1 != '\0');
            if (iVar4 < 1) {
              operator_delete((undefined8 *)(local_58[0] + -0x18));
            }
          }
          goto LAB_0093f95c;
        }
        if ((undefined8 *)(local_58[0] + -0x18) != &DAT_016128d0) {
          piVar10 = (int *)(local_58[0] + -8);
          do {
            iVar4 = *piVar10;
                    /* try { // try from 0093f9fc to 00a3fa13 has its CatchHandler @ 0093fe1c */
            cVar1 = '\x01';
            bVar2 = (bool)ExclusiveMonitorPass(piVar10,0x10);
            if (bVar2) {
              *piVar10 = iVar4 + -1;
              cVar1 = ExclusiveMonitorsStatus();
            }
          } while (cVar1 != '\0');
          if (iVar4 < 1) {
            operator_delete((undefined8 *)(local_58[0] + -0x18));
          }
        }
      }
      FUN_010edbf8();
    }
  }
LAB_0093f95c:
                    /* try { // try from 0093f964 to 00a3f993 has its CatchHandler @ 0093ff50 */
  if (lVar3 == local_38) {
    return;
  }
                    /* WARNING: Subroutine does not return */
                    /* try { // try from 0093fabc to 00a3facf has its CatchHandler @ 0093feb0 */
  __stack_chk_fail();
}
