:local tag "ZhaaMon-Binding:"
:local placeholder "192.0.2.1/32"
:local updated 0
:foreach q in=[/queue simple find where comment~"^ZhaaMon-Binding:"] do={
    :do {
        :local cmt [/queue simple get $q comment]
        :local bid [:pick $cmt [:len $tag] [:len $cmt]]
        :local addr [/ip hotspot ip-binding get $bid address]
        :local mac ""
        :local target ""
        :if ([:len $addr] > 0 && $addr != "-" && $addr != "0.0.0.0" && $addr != "0.0.0.0/0" && $addr != "::" && $addr != "::/0") do={
            :set target $addr
        } else={
            :set mac [/ip hotspot ip-binding get $bid mac-address]
            :if ([:len $mac] > 0 && $mac != "-") do={
                :foreach h in=[/ip hotspot host find where mac-address=$mac] do={
                    :local ip [/ip hotspot host get $h address]
                    :if ([:len $ip] > 0) do={ :set target $ip }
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
    } on-error={
        :log warning "ZhaaMon Binding Limit Sync: failed to update one queue"
    }
}
:if ($updated > 0) do={
    :log info ("ZhaaMon Binding Limit Sync: " . $updated . " queue(s) updated")
}
