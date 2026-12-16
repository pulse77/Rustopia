/* WARNING: Removing unreachable block (ram,0x0094143c) */
/* WARNING: Removing unreachable block (ram,0x0094145c) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Tile::GetOvenString() */

void Tile::GetOvenString(void)

{
  int iVar1;
  int iVar2;
  char cVar3;
  bool bVar4;
  long lVar5;
  uint uVar6;
  int iVar7;
  long in_x0;
  TileExtra *pTVar8;
  ItemInfoManager *this;
  long lVar9;
  long *plVar10;
  uint uVar11;
  undefined8 *in_x8;
  int *piVar12;
  ulong uVar13;
  long local_98;
  long local_90;
  undefined1 auStack_88 [8];
  undefined8 local_80 [3];
  long local_68;

                    /* try { // try from 009412c0 to 00a412c7 has its CatchHandler @ 009412cc */
  lVar5 = ___stack_chk_guard;
                    /* try { // try from 009412c8 to 00a412eb has its CatchHandler @ 009411b4 */
                    /* catch() { ... } // from try @ 009412c0 with catch @ 009412cc */
                    /* try { // try from 009412ec to 00a412fb has its CatchHandler @ 00941338 */
  local_68 = ___stack_chk_guard;
  pTVar8 = *(TileExtra **)(in_x0 + 0x28);
                    /* try { // try from 009412fc to 00a4133f has its CatchHandler @ 009411b4 */
  if (((pTVar8 == (TileExtra *)0x0) || (pTVar8[8] != (TileExtra)0x37)) ||
     (*(int *)(pTVar8 + 0x34) == 0)) {
    FUN_010edbf8();
  }
  else {
    TileExtra::GetGrowth(pTVar8);
    FUN_010edbf8(local_80,"",auStack_88);
                    /* catch() { ... } // from try @ 00941234 with catch @ 00941330 */
    iVar7 = *(int *)(*(long *)(in_x0 + 0x28) + 0x34);
                    /* catch() { ... } // from try @ 009412ec with catch @ 00941338 */
    if (iVar7 == 6) {
      FUN_010ee814(local_80,"`wCooking on ```9Medium``",0x19);
    }
    else if (iVar7 == 3) {
      FUN_010ee814(local_80,"`wCooking on Low``",0x12);
    }
    else {
      FUN_010ee814(local_80,"`wCooking on ```4High``",0x17);
    }
    pTVar8 = *(TileExtra **)(in_x0 + 0x28);
    if (*(long *)(pTVar8 + 0x58) != *(long *)(pTVar8 + 0x50)) {
      uVar13 = 0;
      do {
        uVar11 = (uint)uVar13;
        uVar6 = TileExtra::GetIDOfPersonWithAccessToLock(pTVar8,uVar11);
        iVar7 = TileExtra::GetIDOfPersonWithAccessToLock(*(TileExtra **)(in_x0 + 0x28),uVar11 | 1);
        if ((((uVar6 | 4) != 0x11dc) && (uVar6 != 0x2d6)) && (uVar6 != 0x11da)) {
          this = (ItemInfoManager *)GetItemInfoManager();
          lVar9 = ItemInfoManager::GetItemByIDSafe(this,uVar6);
          if ((lVar9 != 0) && (*(int *)(lVar9 + 0x2c) != -1)) {
            FUN_010ee814(local_80,"\n",1);
            iVar1 = *(int *)(lVar9 + 0x2c);
            if (iVar1 < 1) {
              if (iVar1 < -1) {
                iVar2 = 0;
                if (-iVar1 != 0) {
                  iVar2 = (iVar7 * 100) / -iVar1;
                }
                if (iVar2 < 100) {
                  FUN_010ee814(local_80,"`8Perfect ",10);
                }
                else if (iVar2 < 0x78) {
                  FUN_010ee814(local_80,"`#Overcooked ",0xd);
                }
                else {
                  FUN_010ee814(local_80,"`bBurnt ",8);
                }
              }
              else {
                FUN_010ee814(local_80,&DAT_0111e632,2);
              }
            }
            else {
              iVar2 = 0;
              if (iVar1 != 0) {
                iVar2 = (iVar7 * 100) / iVar1;
              }
              if (iVar2 < 0x14) {
                FUN_010ee814(local_80,"`3Raw ",6);
              }
              else if (iVar2 < 0x28) {
                FUN_010ee814(local_80,"`7Cold ",7);
              }
              else if (iVar2 < 0x3c) {
                FUN_010ee814(local_80,"`0Uncooked ",0xb);
              }
              else if (iVar2 < 0x50) {
                FUN_010ee814(local_80,"`9Underdone ",0xc);
              }
              else if (iVar2 < 0x5f) {
                FUN_010ee814(local_80,"`6Cooked ",9);
              }
              else if (iVar2 < 0x69) {
                FUN_010ee814(local_80,"`8Perfect ",10);
              }
              else if (iVar2 < 0x78) {
                FUN_010ee814(local_80,"`4Well-Done ",0xc);
              }
              else if (iVar2 < 0x8c) {
                FUN_010ee814(local_80,"`#Overcooked ",0xd);
              }
              else {
                FUN_010ee814(local_80,"`bBurnt ",8);
              }
            }
            ItemInfo::GetBaseName(SUB81(lVar9,0));
            plVar10 = (long *)FUN_010ee814(&local_98,"``",2);
            local_90 = *plVar10;
            *plVar10 = (long)&DAT_016128e8;
            FUN_010ee654(local_80,&local_90);
            if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
              piVar12 = (int *)(local_90 + -8);
              do {
                iVar7 = *piVar12;
                cVar3 = '\x01';
                bVar4 = (bool)ExclusiveMonitorPass(piVar12,0x10);
                if (bVar4) {
                  *piVar12 = iVar7 + -1;
                  cVar3 = ExclusiveMonitorsStatus();
                }
              } while (cVar3 != '\0');
              if (iVar7 < 1) {
                operator_delete((undefined8 *)(local_90 + -0x18));
              }
            }
            if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
              piVar12 = (int *)(local_98 + -8);
              do {
                iVar7 = *piVar12;
                cVar3 = '\x01';
                bVar4 = (bool)ExclusiveMonitorPass(piVar12,0x10);
                if (bVar4) {
                  *piVar12 = iVar7 + -1;
                  cVar3 = ExclusiveMonitorsStatus();
                }
              } while (cVar3 != '\0');
              if (iVar7 < 1) {
                operator_delete((undefined8 *)(local_98 + -0x18));
              }
            }
          }
        }
        pTVar8 = *(TileExtra **)(in_x0 + 0x28);
        uVar13 = (ulong)(uVar11 + 2);
      } while (uVar13 < (ulong)(*(long *)(pTVar8 + 0x58) - *(long *)(pTVar8 + 0x50) >> 2));
    }
    *in_x8 = local_80[0];
  }
  if (lVar5 == local_68) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
