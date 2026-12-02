:local tag "ZhaaMon-Binding:"
:local placeholder "192.0.2.1/32"
:local updated 0
:local removed 0
:foreach q in=[/queue simple find where comment~"^ZhaaMon-Binding:"] do={
    :do {
        :local cmt [/queue simple get $q comment]
        :local key [:pick $cmt [:len $tag] [:len $cmt]]
        :local addr ""
        :local mac ""
        :local target ""
        :local removeOrphan false
        :if ($key ~ "^[*][0-9A-Fa-f]+\$") do={
            :set addr [:tostr [/ip hotspot ip-binding get $key address]]
            :set mac [/ip hotspot ip-binding get $key mac-address]
        } else={
            :if ($key ~ "^([0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}\$") do={
                :local matches [/ip hotspot ip-binding find where mac-address=$key]
                :if (([:len $matches] = 0) && ($key ~ "^([0-9A-F]{2}:){5}[0-9A-F]{2}\$") && ($key != "00:00:00:00:00:00") && ($key != "FF:FF:FF:FF:FF:FF")) do={
                    # Konfirmasi dengan MAC sebagai teks sebelum menghapus.
                    :local hasBinding false
                    :local textMatches 0
                    :foreach bindingRef in=[/ip hotspot ip-binding find] do={
                        :local bindingMac [:tostr [/ip hotspot ip-binding get $bindingRef mac-address]]
                        :if ($bindingMac = $key) do={
                            :set hasBinding true
                            :set textMatches ($textMatches + 1)
                            :set addr [:tostr [/ip hotspot ip-binding get $bindingRef address]]
                            :set mac [/ip hotspot ip-binding get $bindingRef mac-address]
                        }
                        :if ($bindingMac ~ "[a-f]") do={ :error "unexpected MAC case during cleanup" }
                    }
                    :if ($textMatches > 1) do={ :error "ambiguous MAC binding" }
                    :if (($hasBinding = false) && ([:len [/ip hotspot ip-binding find where mac-address=$key]] = 0) && ([/queue simple get $q comment] = $cmt)) do={
                        :set removeOrphan true
                    }
                }
                :if ([:len $matches] = 1) do={
                    :local bindingId [:pick $matches 0]
                    :set addr [:tostr [/ip hotspot ip-binding get $bindingId address]]
                    :set mac [/ip hotspot ip-binding get $bindingId mac-address]
                }
            } else={ :error "invalid queue tag" }
        }
        :if ($removeOrphan) do={
            /queue simple remove $q
            :set removed ($removed + 1)
            :log info ("ZhaaMon Binding Limit Sync: removed queue without IP binding for " . $key)
        } else={
            :if ([:len $addr] > 0 && $addr != "-" && $addr != "0.0.0.0" && $addr != "0.0.0.0/0" && $addr != "::" && $addr != "::/0") do={
                :set target $addr
            } else={
                :if ([:len [:tostr $mac]] > 0 && [:tostr $mac] != "-") do={
                    :foreach h in=[/ip hotspot host find where mac-address=$mac] do={
                        :local ip [:tostr [/ip hotspot host get $h address]]
                        :if ([:len $target] = 0 && [:len $ip] > 0 && $ip != "0.0.0.0" && $ip != "::") do={ :set target $ip }
                    }
                    :if ([:len $target] = 0) do={
                        :foreach session in=[/ip hotspot active find where mac-address=$mac] do={
                            :local ip [:tostr [/ip hotspot active get $session address]]
                            :if ([:len $target] = 0 && [:len $ip] > 0 && $ip != "0.0.0.0" && $ip != "::") do={ :set target $ip }
                        }
                    }
                }
                :if ([:len $target] = 0) do={ :set target $placeholder }
            }
            :if ($target ~ "/") do={
                :set target $target
            } else={
                :if ($target ~ ":") do={ :set target ($target . "/128") } else={ :set target ($target . "/32") }
            }
            :local lama [/queue simple get $q target]
            :if ($lama != $target) do={
                /queue simple set $q target=$target
                :log info ("ZhaaMon Binding Limit Sync: " . $lama . " -> " . $target)
                :set updated ($updated + 1)
            }
        }
    } on-error={
        :log warning "ZhaaMon Binding Limit Sync: failed to update one queue"
    }
}
:if ($updated > 0) do={
    :log info ("ZhaaMon Binding Limit Sync: " . $updated . " queue(s) updated")
}
:if ($removed > 0) do={
    :log info ("ZhaaMon Binding Limit Sync: " . $removed . " orphan queue(s) removed")
}
