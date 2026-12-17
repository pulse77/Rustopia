
bool FUN_140c71070(longlong param_1,undefined4 param_2,undefined8 param_3,char param_4)

{
  int *piVar1;
  char cVar2;
  uint uVar3;
  char cVar4;
  byte bVar5;
  short sVar6;
  int iVar7;
  undefined8 uVar8;
  longlong lVar9;
  longlong lVar10;
  uint uVar11;
  bool bVar12;
  
  if ((((*(char *)(param_1 + 0x5c) == '\0') ||
       ((((param_4 != '\0' && ((*(int *)(param_1 + 0x60) == 2 || (*(int *)(param_1 + 0x60) == 7))))
         || (*(int *)(param_1 + 0x60) == 5)) ||
        ((*(int *)(param_1 + 0x60) == 3 &&
         ((cVar4 = FUN_140c72990(), cVar4 != '\0' || ((*(byte *)(param_1 + 0x52) & 0x80) != 0)))))))
       ) || ((piVar1 = (int *)(param_1 + 0x60), *piVar1 == 6 &&
             ((*(longlong *)(param_1 + 0x78) != 0 &&
              (cVar4 = FUN_140c84100(*(longlong *)(param_1 + 0x78),param_2,param_1,1), cVar4 != '\0'
              )))))) ||
     ((*piVar1 == 0xd &&
      ((*(longlong *)(param_1 + 0x78) != 0 &&
       (cVar4 = FUN_140c85090(*(longlong *)(param_1 + 0x78),param_2,param_1), cVar4 != '\0')))))) {
LAB_140c71172:
    bVar12 = false;
  }
  else {
    if (*piVar1 == 8) {
      sVar6 = FUN_140c6d720(param_1);
      if (sVar6 == 0x125a) {
        uVar8 = FUN_140b3c030();
        lVar9 = FUN_140b3c390(uVar8);
        if (lVar9 != 0) {
          uVar8 = FUN_140b3c030();
          lVar9 = FUN_140b3c390(uVar8);
          bVar5 = FUN_140c16a00(lVar9 + 0x2f0,0x6a0);
LAB_140c71170:
          if (bVar5 != 0) goto LAB_140c71172;
        }
      }
      else {
        sVar6 = FUN_140c6d720(param_1);
        if (sVar6 != 0x32b6) {
          sVar6 = FUN_140c6d720(param_1);
          if (sVar6 == 0x1262) {
            uVar8 = FUN_140b3c030();
            lVar9 = FUN_140b3c390(uVar8);
            if (lVar9 != 0) {
              uVar8 = FUN_140b3c030();
              lVar9 = FUN_140b3c390(uVar8);
              if (*(char *)(lVar9 + 800) == '\0') goto LAB_140c711fc;
              goto LAB_140c7141c;
            }
            goto LAB_140c711fc;
          }
          sVar6 = FUN_140c6d720(param_1);
          if (sVar6 == 0x1266) {
            uVar8 = FUN_140b3c030();
            lVar9 = FUN_140b3c390(uVar8);
            if (lVar9 != 0) {
              uVar8 = FUN_140b3c030();
              lVar9 = FUN_140b3c390(uVar8);
              if (*(char *)(lVar9 + 0x321) != '\0') {
                return (bool)(*(byte *)(param_1 + 0x52) >> 6 & 1);
              }
            }
            goto LAB_140c711fc;
          }
          sVar6 = FUN_140c6d720(param_1);
          if (sVar6 == 0x1288) {
            uVar8 = FUN_140b3c030();
            lVar9 = FUN_140b3c390(uVar8);
            if (lVar9 != 0) {
              uVar8 = FUN_140b3c030();
              lVar9 = FUN_140b3c390(uVar8);
              if (*(char *)(lVar9 + 0x322) != '\0') {
                return (bool)(*(byte *)(param_1 + 0x52) >> 6 & 1);
              }
            }
            goto LAB_140c711fc;
          }
          goto LAB_140c712a0;
        }
        lVar9 = FUN_140b3c030();
        if (lVar9 == 0) goto LAB_140c711ba;
        uVar8 = FUN_140b3c030();
        cVar4 = FUN_140b3fc30(uVar8);
        bVar12 = cVar4 == '\0';
LAB_140c711b8:
        if (bVar12) goto LAB_140c71172;
      }
    }
    else {
LAB_140c712a0:
      iVar7 = *(int *)(param_1 + 0x60);
      if (iVar7 == 10) {
        cVar4 = *(char *)(param_1 + 0x52);
        uVar8 = FUN_140b3c030();
        lVar9 = FUN_140b3c390(uVar8);
        if (lVar9 != 0) {
          uVar8 = FUN_140b3c030();
          lVar9 = FUN_140b3c390(uVar8);
          cVar2 = *(char *)(lVar9 + 0x2a4);
          uVar8 = FUN_140b3c030();
          lVar9 = FUN_140b3c390(uVar8);
          uVar3 = *(uint *)(lVar9 + 0x298);
          if (cVar2 != '\0') {
            uVar11 = (uint)*(byte *)(*(longlong *)(param_1 + 0x78) + 0x80);
            if (cVar4 < '\0') {
              return uVar3 != uVar11;
            }
            cVar4 = FUN_140c72990(param_1,param_2,param_3);
            if (cVar4 != '\0') {
              bVar12 = uVar3 == uVar11;
              goto LAB_140c711b8;
            }
            goto LAB_140c711ba;
          }
        }
        if (-1 < cVar4) {
          bVar5 = FUN_140c72990(param_1,param_2,param_3);
          goto LAB_140c71170;
        }
        goto LAB_140c71172;
      }
      if (iVar7 == 0xb) {
        lVar9 = *(longlong *)(param_1 + 0x78);
        uVar8 = FUN_140b3c030();
        lVar10 = FUN_140b3c390(uVar8);
        if (lVar10 != 0) {
          if (lVar9 == 0) {
LAB_140c713a4:
            iVar7 = 3;
            if (lVar9 == 0) goto LAB_140c711ba;
          }
          else {
            bVar5 = *(byte *)(lVar9 + 9);
            if ((bVar5 & 0x40) == 0) {
              if ((bVar5 & 0x80) == 0) goto LAB_140c713a4;
              iVar7 = 1;
            }
            else if ((bVar5 & 0x80) == 0) {
              iVar7 = 2;
            }
            else {
              iVar7 = 0;
            }
          }
          if (((*(int *)(lVar10 + 0x98) != *(int *)(lVar9 + 0xf8)) ||
              (*(int *)(lVar10 + 0xa4) < iVar7)) &&
             (cVar4 = FUN_140c72990(param_1,*(undefined4 *)(lVar10 + 0x144),param_3), cVar4 == '\0')
             ) {
            bVar5 = *(byte *)(param_1 + 0x52) & 0x80;
            goto LAB_140c71170;
          }
          goto LAB_140c71172;
        }
      }
      else if (iVar7 == 0xc) {
        if (*(longlong *)(param_1 + 0x78) != 0) {
          return 0 < *(int *)(*(longlong *)(param_1 + 0x78) + 0x140);
        }
      }
      else {
        if (iVar7 == 4) {
LAB_140c711fc:
          return (bool)(~(*(byte *)(param_1 + 0x52) >> 6) & 1);
        }
        if (iVar7 == 9) {
LAB_140c7141c:
          return (bool)(*(byte *)(param_1 + 0x52) >> 6 & 1);
        }
      }
    }
LAB_140c711ba:
    bVar12 = true;
  }
  return bVar12;
}


