undefined4 FUN_140280674(undefined8 *param_1)

{
  ulonglong uVar1;
  int iVar2;
  undefined4 uVar3;
  undefined8 *puVar4;
  size_t sVar5;
  
  puVar4 = param_1;
  if (0xf < (ulonglong)param_1[3]) {
    puVar4 = (undefined8 *)*param_1;
  }
  uVar1 = param_1[2];
  sVar5 = 0x13;
  if (uVar1 < 0x13) {
    sVar5 = uVar1;
  }
  if (((sVar5 == 0) || (iVar2 = memcmp(puVar4,"TILE_COLLISION_NONE",sVar5), iVar2 == 0)) &&
     (uVar1 == 0x13)) {
    uVar3 = 0;
  }
  else {
    puVar4 = param_1;
    if (0xf < (ulonglong)param_1[3]) {
      puVar4 = (undefined8 *)*param_1;
    }
    sVar5 = 0x1b;
    if (uVar1 < 0x1b) {
      sVar5 = uVar1;
    }
    if (((sVar5 == 0) || (iVar2 = memcmp(puVar4,"TILE_COLLISION_JUMP_THROUGH",sVar5), iVar2 == 0))
       && (uVar1 == 0x1b)) {
      uVar3 = 2;
    }
    else {
      puVar4 = param_1;
      if (0xf < (ulonglong)param_1[3]) {
        puVar4 = (undefined8 *)*param_1;
      }
      sVar5 = 0x18;
      if (uVar1 < 0x18) {
        sVar5 = uVar1;
      }
      if (((sVar5 == 0) || (iVar2 = memcmp(puVar4,"TILE_COLLISION_JUMP_DOWN",sVar5), iVar2 == 0)) &&
         (uVar1 == 0x18)) {
        uVar3 = 7;
      }
      else {
        puVar4 = param_1;
        if (0xf < (ulonglong)param_1[3]) {
          puVar4 = (undefined8 *)*param_1;
        }
        sVar5 = 0x16;
        if (uVar1 < 0x16) {
          sVar5 = uVar1;
        }
        if (((sVar5 == 0) || (iVar2 = memcmp(puVar4,"TILE_COLLISION_GATEWAY",sVar5), iVar2 == 0)) &&
           (uVar1 == 0x16)) {
          uVar3 = 3;
        }
        else {
          puVar4 = param_1;
          if (0xf < (ulonglong)param_1[3]) {
            puVar4 = (undefined8 *)*param_1;
          }
          sVar5 = 0x15;
          if (uVar1 < 0x15) {
            sVar5 = uVar1;
          }
          if (((sVar5 == 0) || (iVar2 = memcmp(puVar4,"TILE_COLLISION_IF_OFF",sVar5), iVar2 == 0))
             && (uVar1 == 0x15)) {
            uVar3 = 4;
          }
          else {
            puVar4 = param_1;
            if (0xf < (ulonglong)param_1[3]) {
              puVar4 = (undefined8 *)*param_1;
            }
            sVar5 = 0x14;
            if (uVar1 < 0x14) {
              sVar5 = uVar1;
            }
            if (((sVar5 == 0) || (iVar2 = memcmp(puVar4,"TILE_COLLISION_IF_ON",sVar5), iVar2 == 0))
               && (uVar1 == 0x14)) {
              uVar3 = 9;
            }
            else {
              puVar4 = param_1;
              if (0xf < (ulonglong)param_1[3]) {
                puVar4 = (undefined8 *)*param_1;
              }
              sVar5 = 0x16;
              if (uVar1 < 0x16) {
                sVar5 = uVar1;
              }
              if (((sVar5 == 0) ||
                  (iVar2 = memcmp(puVar4,"TILE_COLLISION_ONE_WAY",sVar5), iVar2 == 0)) &&
                 (uVar1 == 0x16)) {
                uVar3 = 5;
              }
              else {
                puVar4 = param_1;
                if (0xf < (ulonglong)param_1[3]) {
                  puVar4 = (undefined8 *)*param_1;
                }
                sVar5 = 0x12;
                if (uVar1 < 0x12) {
                  sVar5 = uVar1;
                }
                if (((sVar5 == 0) || (iVar2 = memcmp(puVar4,"TILE_COLLISION_VIP",sVar5), iVar2 == 0)
                    ) && (uVar1 == 0x12)) {
                  uVar3 = 6;
                }
                else {
                  puVar4 = param_1;
                  if (0xf < (ulonglong)param_1[3]) {
                    puVar4 = (undefined8 *)*param_1;
                  }
                  sVar5 = 0x18;
                  if (uVar1 < 0x18) {
                    sVar5 = uVar1;
                  }
                  if (((sVar5 == 0) ||
                      (iVar2 = memcmp(puVar4,"TILE_COLLISION_ADVENTURE",sVar5), iVar2 == 0)) &&
                     (uVar1 == 0x18)) {
                    uVar3 = 8;
                  }
                  else {
                    puVar4 = param_1;
                    if (0xf < (ulonglong)param_1[3]) {
                      puVar4 = (undefined8 *)*param_1;
                    }
                    sVar5 = 0x16;
                    if (uVar1 < 0x16) {
                      sVar5 = uVar1;
                    }
                    if (((sVar5 == 0) ||
                        (iVar2 = memcmp(puVar4,"TILE_COLLISION_FACTION",sVar5), iVar2 == 0)) &&
                       (uVar1 == 0x16)) {
                      uVar3 = 10;
                    }
                    else {
                      puVar4 = param_1;
                      if (0xf < (ulonglong)param_1[3]) {
                        puVar4 = (undefined8 *)*param_1;
                      }
                      sVar5 = 0x14;
                      if (uVar1 < 0x14) {
                        sVar5 = uVar1;
                      }
                      if (((sVar5 == 0) ||
                          (iVar2 = memcmp(puVar4,"TILE_COLLISION_GUILD",sVar5), iVar2 == 0)) &&
                         (uVar1 == 0x14)) {
                        uVar3 = 0xb;
                      }
                      else {
                        if (0xf < (ulonglong)param_1[3]) {
                          param_1 = (undefined8 *)*param_1;
                        }
                        sVar5 = 0x14;
                        if (uVar1 < 0x14) {
                          sVar5 = uVar1;
                        }
                        if (((sVar5 == 0) ||
                            (iVar2 = memcmp(param_1,"TILE_COLLISION_CLOUD",sVar5), iVar2 == 0)) &&
                           (uVar1 == 0x14)) {
                          uVar3 = 0xc;
                        }
                        else {
                          uVar3 = 1;
                        }
                      }
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  }
  return uVar3;
}
